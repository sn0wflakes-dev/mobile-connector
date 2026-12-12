use gpui_kit::{
    App, Entity, ParentElement,
    Role::Dialog,
    Styled, Window,
    base::{DialogDescription, DialogTitle},
    component::{
        WindowExt,
        button::Button,
        dialog::{DialogFooter, DialogHeader},
    },
};
use shared::Session;

pub(crate) fn open(session: Entity<Session>, window: &mut Window, cx: &mut App) {
    let Some((name, fp)) = session
        .read(cx)
        .pending()
        .map(|p| (p.name().to_owned(), libnet::short(p.fp())))
    else {
        return;
    };

    window.open_dialog(cx, move |dialog, _, _| {
        let accept = session.clone();
        let close = session.clone();

        dialog
            .centered()
            .overlay(true)
            .overlay_closable(false)
            .keyboard(false)
            .close_button(false)
            .content(|content, _, _| {
                content
                    .child(DialogHeader::new()
                            .child(DialogTitle::new().child("Pairing Request"))
                            .child(DialogDescription::new().child(
                                "Another device want to content. \
                                Accept the request to pair",
                            )),
                    )
                    .child(DialogFooter::new()
                            .justify_end()
                            .child(Button::new("decline").label("Decline").on_click(|_, _, cx| {
                                accept.update(cx, |session, cx| session.reject(cx));
                            }))
                            .child(Button::new("accept").label("Accept").on_click(|_, _, cx| {
                                accept.update(cx, |session, cx| session.accept(cx));
                            })),
                    )
            })
    });
}
