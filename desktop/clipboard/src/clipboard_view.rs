use gpui_kit::{ParentElement, Render, Styled, div};

pub struct ClipboardView;

impl ClipboardView {
    pub fn new() -> Self {
        Self
    }
}

impl Render for ClipboardView {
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
            .child(div().text_xl().child("Clipboard"))
            .child("Feature not Ready yet")
    }
}
