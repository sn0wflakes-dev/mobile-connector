use gpui_kit::{
    AppContext, TaskExt, WindowOptions, application, assets,
    private::anyhow::{self, Ok},
};
use libnet::NetConfig;
use shared::{Net, Session};
use storage::{ApplicationPath, Config};

use crate::root::RootView;

mod root;

fn main() -> anyhow::Result<()> {
    let paths = ApplicationPath::init()?;
    let config = Config::load_or_create(paths.config_file())?;

    let net_cfg = NetConfig::new(
        paths.cert().to_path_buf(),
        paths.key().to_path_buf(),
        paths.allowed().to_path_buf(),
    )
    .with_listen_addr(config.listen_addr()?)
    .with_enroll_addr(config.enroll_addr()?)
    .with_public_enroll_addr(config.public_enroll_addr());

    let (net, events) = libnet::spawn(net_cfg)?;
    let paired_file = paths.paired().to_path_buf();

    application().with_assets(assets::Assets).run(move |cx| {
        gpui_kit::init(cx);

        libui::init(cx);

        cx.set_global(Net::new(net));
        let session = cx.new(|cx| Session::new(paired_file, events, cx));

        gpui_kit::open_window(WindowOptions::default(), cx, move |window, cx| {
            cx.new(|cx| RootView::new(session, window, cx))
        })
        .detach_and_log_err(cx);
    });

    Ok(())
}
