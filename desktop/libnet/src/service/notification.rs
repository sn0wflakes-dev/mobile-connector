use base64::{Engine, engine::general_purpose::STANDARD};
use notify_rust::{Image, Notification};

use crate::core::{Event, Observer};

pub struct NotificationService;

impl Observer for NotificationService {
    fn name(&self) -> &'static str {
        "notification"
    }

    fn on_event(&self, event: &Event) {
        if let Event::NotificationReceived {
            notification: n, ..
        } = event
        {
            let image_bytes = STANDARD
                .decode(&n.icon)
                .expect("Failed to parse base64 string");

            let img =
                image::load_from_memory(&image_bytes).expect("Failed to load image from memory");
            let rgba = img.to_rgba8();
            let (width, height) = rgba.dimensions();

            let width = i32::try_from(width);
            let height = i32::try_from(height);

            let image = Image::from_rgba(width.unwrap(), height.unwrap(), rgba.into_raw());

            Notification::new()
                .summary(format!("{0} on {1}", n.title, n.app).as_str())
                .body(n.text.as_str())
                .image_data(image.unwrap())
                .show()
                .unwrap();
        }
    }
}
