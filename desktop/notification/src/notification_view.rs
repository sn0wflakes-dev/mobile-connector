use gpui_kit::{ParentElement, Render, Styled, div};

pub struct NotificationView;

impl NotificationView {
    pub fn new() -> Self {
        Self
    }
}

impl Render for NotificationView {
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
            .child(div().text_xl().child("Notification"))
            .child("Feature not Ready yet")
    }
}
