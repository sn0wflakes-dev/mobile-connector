use std::{
    io,
    net::SocketAddr,
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

use tokio::{
    net::TcpListener,
    sync::{broadcast, mpsc},
};

use crate::{
    core::{Event, EventBus},
    service::{notification::NotificationService, slider::SliderService},
    transports::{
        Inbound,
        pair::{PairingEvent, PairingEvents},
        server::{self, ServerCtx},
        tls::{
            TlsError,
            allowlist::{forget, load_allowed_client},
            identity::{Fingerprint, ensure_identity},
            tls::build_acceptor,
            verifier::Allowed,
        },
        token_enrollment::{self, EnrollmentCtx},
    },
    utils::token::Tokens,
};

pub const PAIRING_CODE_TTL: Duration = Duration::from_secs(600);
pub const URI_SCHEME: &str = "connectr";

#[derive(Debug, thiserror::Error)]
pub enum NetError {
    #[error(transparent)]
    Tls(#[from] TlsError),

    #[error("failed to start network task: {0}")]
    Io(#[from] io::Error),
}

#[derive(Debug, Clone)]
pub struct NetConfig {
    listen_addr: SocketAddr,
    enroll_addr: SocketAddr,
    public_enroll_addr: String,
    cert: PathBuf,
    key: PathBuf,
    allowed: PathBuf,
    default_service: bool,
}

impl NetConfig {
    pub fn new(cert: PathBuf, key: PathBuf, allowed: PathBuf) -> Self {
        Self {
            listen_addr: ([0, 0, 0, 0], 8443).into(),
            enroll_addr: ([0, 0, 0, 0], 8444).into(),
            public_enroll_addr: "127.0.0.1:8444".into(),
            cert,
            key,
            allowed,
            default_service: true,
        }
    }

    pub fn with_listen_addr(mut self, addr: SocketAddr) -> Self {
        self.listen_addr = addr;
        self
    }

    pub fn with_enroll_addr(mut self, addr: SocketAddr) -> Self {
        self.enroll_addr = addr;
        self
    }

    pub fn with_public_enroll_addr(mut self, addr: impl Into<String>) -> Self {
        self.public_enroll_addr = addr.into();
        self
    }

    pub fn with_default_service(mut self, on: bool) -> Self {
        self.default_service = on;
        self
    }

    pub fn cert(&self) -> &Path {
        &self.cert
    }

    pub fn key(&self) -> &Path {
        &self.key
    }
}

struct Inner {
    public_enroll_addr: String,
    allowed_path: PathBuf,
    fp: Fingerprint,
    allowed: Allowed,
    tokens: Arc<Tokens>,
    revoke: broadcast::Sender<Fingerprint>,
    shutdown: broadcast::Sender<()>,
    pair_tx: mpsc::UnboundedSender<PairingEvent>,
    bus: Arc<EventBus>,
    rt: tokio::runtime::Handle,
    listen_addr: SocketAddr,
    enroll_addr: SocketAddr,
}

impl Drop for Inner {
    fn drop(&mut self) {
        let _ = self.shutdown.send(());
    }
}

#[derive(Clone)]
pub struct NetHandler(Arc<Inner>);

impl NetHandler {
    pub fn pairing_uri(&self) -> String {
        let token = self.0.tokens.build(&self.0.fp, PAIRING_CODE_TTL);
        format!(
            "{URI_SCHEME}://enroll?addr={}&token={token}",
            self.0.public_enroll_addr
        )
    }

    pub fn is_allowed(&self, fp: &Fingerprint) -> bool {
        self.0.allowed.read().unwrap().contains(fp)
    }

    pub fn revoke(&self, fp: &Fingerprint) {
        if let Err(e) = forget(&self.0.allowed_path, &self.0.allowed, fp) {
            eprintln!("[net] failed to save allowed list: {e}");
        }

        let _ = self.0.revoke.send(*fp);
    }

    pub fn fingerprint(&self) -> &Fingerprint {
        &self.0.fp
    }

    pub fn listen_addr(&self) -> SocketAddr {
        self.0.listen_addr
    }

    pub fn enroll_addr(&self) -> SocketAddr {
        self.0.enroll_addr
    }

    pub fn bus(&self) -> &Arc<EventBus> {
        &self.0.bus
    }

    pub fn shutdown(&self) {
        let _ = self.0.shutdown.send(());
    }
}

pub fn spawn(cfg: NetConfig) -> Result<(NetHandler, PairingEvents), NetError> {
    let fp = ensure_identity(&cfg.cert, &cfg.key, "connectr")?;
    let allowed = load_allowed_client(&cfg.allowed)?;
    let tokens = Arc::new(Tokens::default());
    let acceptor = build_acceptor(&cfg.cert, &cfg.key, Some(allowed.clone()))?;
    let enroll_acceptor = build_acceptor(&cfg.cert, &cfg.key, None)?;

    let (pair_tx, pair_rx) = mpsc::unbounded_channel();
    let (revoke, _) = broadcast::channel(16);
    let (shutdown, mut stop) = broadcast::channel(1);
    let bus = Arc::new(EventBus::new(64));

    let (ready_tx, ready_rx) = std::sync::mpsc::channel();

    let thread = {
        let (allowed, tokens, revoke, shutdown, pair_tx, bus) = (
            allowed.clone(),
            tokens.clone(),
            revoke.clone(),
            shutdown.clone(),
            pair_tx.clone(),
            bus.clone(),
        );
        let allowed_path = cfg.allowed.clone();
        let (listen_addr, enroll_addr, services) =
            (cfg.listen_addr, cfg.enroll_addr, cfg.default_service);

        move || {
            let rt = match tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
            {
                Ok(rt) => rt,
                Err(e) => return drop(ready_tx.send(Err(e))),
            };

            let bound = rt.block_on(async {
                Ok::<_, io::Error>((
                    TcpListener::bind(listen_addr).await?,
                    TcpListener::bind(enroll_addr).await?,
                ))
            });

            let (listener, enroll_listener) = match bound {
                Ok(l) => l,
                Err(e) => return drop(ready_tx.send(Err(e))),
            };

            let addrs = (listener.local_addr(), enroll_listener.local_addr());
            let (Ok(listen_addr), Ok(enroll_addr)) = addrs else {
                return drop(ready_tx.send(Err(io::Error::other("cannot read bound address"))));
            };

            let _ = ready_tx.send(Ok((rt.handle().clone(), listen_addr, enroll_addr)));
            rt.block_on(async move {
                let (inbound_tx, mut inbound_rx) = mpsc::channel::<Inbound>(256);

                if services {
                    bus.subscribe(Arc::new(NotificationService));
                    bus.subscribe(Arc::new(SliderService));
                }

                let pushb = bus.clone();
                tokio::spawn(async move {
                    while let Some(Inbound { peer, packet }) = inbound_rx.recv().await {
                        pushb.publish(Event::from_packet(peer, packet));
                    }
                });

                tokio::spawn(token_enrollment::enrollment(
                    enroll_listener,
                    Arc::new(EnrollmentCtx {
                        acceptor: enroll_acceptor,
                        tokens,
                        allowed: allowed.clone(),
                        allowed_path,
                        pair_tx,
                    }),
                    shutdown.subscribe(),
                ));

                tokio::spawn(async move {
                    let ctx = ServerCtx {
                        acceptor,
                        allowed,
                        inbound: inbound_tx,
                        revoke,
                        shutdown,
                    };
                    if let Err(e) = server::run(listener, ctx).await {
                        eprintln!("[server] stopped: {e}");
                    }
                });

                let _ = stop.recv().await;
                tokio::time::sleep(Duration::from_millis(300)).await;
            });
        }
    };

    std::thread::Builder::new()
        .name("libnet".into())
        .spawn(thread)?;

    let (rt, listen_addr, enroll_addr) = ready_rx
        .recv()
        .map_err(|_| io::Error::other("network thread exited"))??;

    let handle = NetHandler(Arc::new(Inner {
        public_enroll_addr: cfg.public_enroll_addr,
        allowed_path: cfg.allowed,
        fp,
        allowed,
        tokens,
        revoke,
        shutdown,
        pair_tx,
        bus,
        rt,
        listen_addr,
        enroll_addr,
    }));

    Ok((handle, pair_rx))
}
