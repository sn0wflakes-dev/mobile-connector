use gpui_kit::{ParentElement, Render, Styled, div};

pub struct AboutView;

impl AboutView {
    pub fn new() -> Self {
        Self
    }
}

impl Render for AboutView {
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
            .child(div().text_xl().child("About"))
            .child("Feature not Ready yet")
    }
}
