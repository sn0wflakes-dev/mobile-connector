#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Page {
    #[default]
    Notification,
    Slider,
    Clipboard,
    Settings,
    About,
}

impl Page {
    pub(crate) const ALL: [Page; 5] = [
        Page::Notification,
        Page::Slider,
        Page::Clipboard,
        Page::Settings,
        Page::About,
    ];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Page::Notification => "Notification",
            Page::Slider => "Slider",
            Page::Clipboard => "Clipboard",
            Page::Settings => "Settings",
            Page::About => "About",
        }
    }

    pub(crate) fn id(self) -> &'static str {
        match self {
            Page::Notification => "nav-notification",
            Page::Slider => "nav-slider",
            Page::Clipboard => "nav-clipboard",
            Page::Settings => "nav-settings",
            Page::About => "nav-about",
        }
    }
}
