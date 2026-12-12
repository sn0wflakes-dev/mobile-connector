use enigo::{Direction, Enigo, InputResult, Key, Keyboard, Settings};

use crate::core::{Event, Observer};

pub struct SliderService;

impl Observer for SliderService {
    fn name(&self) -> &'static str {
        "slider"
    }

    fn on_event(&self, event: &crate::core::Event) {
        if let Event::SliderAction { action: a, .. } = event {
            let mut enigo = match Enigo::new(&Settings::default()) {
                Ok(enigo) => enigo,
                Err(err) => {
                    eprintln!("Failed to initialize enigo: {err}");
                    return;
                }
            };

            let result = match a.move_to.as_str() {
                "next" => move_forward(&mut enigo, Key::RightArrow),
                "previous" => move_backward(&mut enigo, Key::LeftArrow),
                _ => {
                    println!("Unknown slider action");
                    Ok(())
                }
            };

            if let Err(err) = result {
                eprintln!("Slider Action is failed: {err}")
            }
        }
    }
}

fn move_backward(enigo: &mut Enigo, key: Key) -> InputResult<()> {
    enigo.key(key, Direction::Click)
}

fn move_forward(enigo: &mut Enigo, key: Key) -> InputResult<()> {
    enigo.key(key, Direction::Click)
}
