use gpui_kit::{ParentElement, Render, Styled, div};

pub struct SliderView;

impl SliderView {
    pub fn new() -> Self {
        Self
    }
}

impl Render for SliderView {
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
            .child(div().text_xl().child("Slider"))
            .child("Feature not Ready yet")
    }
}
