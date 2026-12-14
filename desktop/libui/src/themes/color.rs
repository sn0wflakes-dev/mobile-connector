use std::path::PathBuf;

use gpui_kit::{
    App, SharedString,
    component::{Theme, ThemeRegistry},
};

pub fn init(cx: &mut App) {
    let theme_name = SharedString::from("Catppuccin Mocha");

    ThemeRegistry::watch_dir(PathBuf::from("./colors"), cx, move |cx| {
        let theme = ThemeRegistry::global(cx).themes().get(&theme_name).cloned();

        if let Some(config) = theme {
            Theme::update(cx, |current| current.apply_config(&config));
        };
    })
    .expect("Failed to load GPUI Kit Theme");
}
