use gpui_kit::{
    AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _,
    Subscription, Window, component::ActiveTheme, div,
};
use pair::PairingView;
use shared::Session;
use shell::ShellView;

pub struct RootView {
    session: Entity<Session>,
    pair: Entity<PairingView>,
    shell: Entity<ShellView>,
    _subscription: Vec<Subscription>,
}

impl RootView {
    pub fn new(session: Entity<Session>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let observe = cx.observe(&session, |_, _, cx| cx.notify());
        Self {
            pair: cx.new(|cx| PairingView::new(session.clone(), window, cx)),
            shell: cx.new(|cx| ShellView::new(session.clone(), cx)),
            session,
            _subscription: vec![observe],
        }
    }
}

impl Render for RootView {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl gpui_kit::prelude::IntoElement {
        let screen = if self.session.read(cx).device().is_some() {
            self.shell.clone().into_any_element()
        } else {
            self.pair.clone().into_any_element()
        };

        div().size_full().bg(cx.theme().background).child(screen)
    }
}
