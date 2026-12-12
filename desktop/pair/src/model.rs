use qrcode::{Color, QrCode};

pub(crate) struct QrMatrix {
    size: usize,
    dark: Vec<bool>,
}

impl QrMatrix {
    pub(crate) fn new(data: &str) -> Option<Self> {
        let code = QrCode::new(data.as_bytes()).ok()?;
        Some(Self {
            size: code.width(),
            dark: code
                .to_colors()
                .into_iter()
                .map(|c| c == Color::Dark)
                .collect(),
        })
    }

    pub(crate) fn size(&self) -> usize {
        self.size
    }

    pub(crate) fn is_dark(&self, x: usize, y: usize) -> bool {
        self.dark[y * self.size + x]
    }
}

#[derive(Default)]
pub(crate) struct PairingModel {
    qr: Option<QrMatrix>,
}

impl PairingModel {
    pub(crate) fn show(&mut self, uri: &str) {
        self.qr = QrMatrix::new(uri);
    }

    pub(crate) fn clear(&mut self) {
        self.qr = None;
    }

    pub(crate) fn qr(&self) -> Option<&QrMatrix> {
        self.qr.as_ref()
    }
}
