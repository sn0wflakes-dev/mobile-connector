use gpui_kit::{ParentElement, Render, Styled, div};

pub struct SettingsView;

impl SettingsView {
    pub fn new() -> Self {
        Self
    }
}

impl Render for SettingsView {
    fn render(
        &mut self,
        window: &mut gpui_kit::Window,
        cx: &mut gpui_kit::prelude::Context<Self>,
    ) -> impl gpui_kit::prelude::IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_2()
            .p_4()
            .child(div().text_xl().child("Settings"))
            .child("Feature not Ready yet")
    }
}
