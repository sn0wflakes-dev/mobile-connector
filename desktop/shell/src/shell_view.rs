use clipboard::ClipboardView;
use gpui_kit::{
    AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _,
    component::{
        ActiveTheme,
        sidebar::{Sidebar, SidebarMenu, SidebarMenuItem},
    },
    div,
};
use notification::NotificationView;
use settings::{AboutView, SettingsView};
use shared::Session;
use slider::SliderView;

use crate::model::Page;

pub struct ShellView {
    session: Entity<Session>,
    page: Page,
    notification: Entity<NotificationView>,
    slider: Entity<SliderView>,
    clipboard: Entity<ClipboardView>,
    settings: Entity<SettingsView>,
    about: Entity<AboutView>,
}

impl ShellView {
    pub fn new(session: Entity<Session>, cx: &mut Context<Self>) -> Self {
        Self {
            page: Page::default(),
            notification: cx.new(|_| NotificationView::new()),
            slider: cx.new(|_| SliderView::new()),
            clipboard: cx.new(|_| ClipboardView::new()),
            settings: cx.new(|_| SettingsView::new()),
            about: cx.new(|_| AboutView::new()),
            session,
        }
    }

    fn select(&mut self, page: Page, cx: &mut Context<Self>) {
        if self.page != page {
            self.page = page;
            cx.notify();
        }
    }
}

impl Render for ShellView {
    fn render(
        &mut self,
        window: &mut gpui_kit::Window,
        cx: &mut Context<Self>,
    ) -> impl gpui_kit::prelude::IntoElement {
        let greeting = self
            .session
            .read(cx)
            .device()
            .map(|p| format!("Hello, {}", p.name()))
            .unwrap_or_else(|| "Hello".into());

        let menu = SidebarMenu::new().children(Page::ALL.iter().map(|&page| {
            SidebarMenuItem::new(page.label())
                .id(page.id())
                .active(self.page == page)
                .on_click(cx.listener(move |this, _, _, cx| this.select(page, cx)))
        }));

        let content = match self.page {
            Page::Notification => self.notification.clone().into_any_element(),
            Page::Slider => self.slider.clone().into_any_element(),
            Page::Clipboard => self.clipboard.clone().into_any_element(),
            Page::Settings => self.settings.clone().into_any_element(),
            Page::About => self.about.clone().into_any_element(),
        };

        div()
            .flex()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child(
                Sidebar::<SidebarMenu>::new("shell-sidebar")
                    .header(div().p_2().child(greeting))
                    .child(menu),
            )
            .child(div().flex_1().size_full().child(content))
    }
}
