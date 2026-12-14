use std::time::Duration;

use gpui_kit::{
    AsyncApp, Context, Div, Entity, IntoElement, ParentElement, Pixels, Render, Styled,
    Subscription, Task, Window, black,
    component::{ActiveTheme, white},
    div,
    prelude::FluentBuilder,
    px, rgb,
};
use libnet::PAIRING_CODE_TTL;
use shared::{Net, Session, SessionEvent};

use crate::{
    model::{PairingModel, QrMatrix},
    request_dialog,
};

pub struct PairingView {
    model: PairingModel,
    refresh: Option<Task<()>>,
    _subscription: Vec<Subscription>,
}

impl PairingView {
    pub fn new(session: Entity<Session>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let subscription =
            cx.subscribe_in(
                &session,
                window,
                |this, session, event, window, cx| match event {
                    SessionEvent::SPairRequestEvt => {
                        this.refresh_code(cx);
                        request_dialog::open(session.clone(), window, cx)
                    }
                    SessionEvent::SPairEvt => this.refresh_code(cx),
                    SessionEvent::SUnpairEvt => this.stop(cx),
                },
            );

        let mut this = Self {
            model: PairingModel::default(),
            refresh: None,
            _subscription: vec![subscription],
        };

        if session.read(cx).device().is_none() {
            this.refresh_code(cx);
        };

        this
    }

    fn refresh_code(&mut self, cx: &mut Context<Self>) {
        let uri = cx.global::<Net>().handler().pairing_uri();
        self.model.show(&uri);

        let wait = PAIRING_CODE_TTL.saturating_sub(Duration::from_secs(30));
        self.refresh = Some(cx.spawn(async move |this, cx: &mut AsyncApp| {
            cx.background_executor().timer(wait).await;
            this.update(cx, |this, cx| this.refresh_code(cx)).ok();
        }));
        cx.notify();
    }

    fn stop(&mut self, cx: &mut Context<Self>) {
        self.model.clear();
        self.refresh = None;
        cx.notify();
    }
}

impl Render for PairingView {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl gpui_kit::prelude::IntoElement {
        let label = if self.model.qr().is_some() {
            "Refresh Code"
        } else {
            "Show Pairing Code"
        };

        let mut page = div()
            .flex()
            .flex_col()
            .size_full()
            .items_center()
            .justify_center()
            .gap_3()
            .bg(rgb(0x1e1e2e))
            .text_color(cx.theme().foreground)
            .child(div().text_2xl().child("Connect to Mobile Device"))
            .child(
                div()
                    .text_sm()
                    .text_color(cx.theme().muted_foreground)
                    .child("Scan the QR code with the Connectr app to connect"),
            );

        if let Some(qr) = self.model.qr() {
            page = page.child(
                div()
                    .p_6()
                    .rounded_xl()
                    .bg(rgb(0x1e1e2e))
                    .child(qr_img(qr, px(4.0))),
            );
        }

        page
    }
}

fn qr_img(qr: &QrMatrix, module: Pixels) -> impl IntoElement {
    let size = qr.size();
    let background = rgb(0x1e1e2e);

    div().flex().flex_col().children((0..size).map(|y| {
        div().flex().children((0..size).map(move |x| {
            div().size(module).bg(if qr.is_dark(x, y) {
                rgb(0x45475a)
            } else {
                background
            })
        }))
    }))
}
