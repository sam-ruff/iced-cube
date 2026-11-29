use iced::Element;
use iced::widget::{column, text};
use iced_cube::keys::{Chord, Keymap};
use iced_cube::primitives::slider::{self, Action};

const RANGE: std::ops::RangeInclusive<u8> = 0..=100;
const STEP: u8 = 5;

#[derive(Debug, Clone)]
pub enum Message {
    Volume(u8),
}

#[derive(Debug)]
pub struct Example {
    volume: u8,
    keymap: Keymap<Action>,
}

impl Default for Example {
    fn default() -> Self {
        Self {
            volume: 40,
            keymap: slider::default_keymap().bind(Chord::character('m'), Action::Min),
        }
    }
}

impl Example {
    pub fn update(&mut self, message: Message) {
        let Message::Volume(volume) = message;
        self.volume = volume;
    }

    pub fn view(&self) -> Element<'_, Message> {
        // The slider resolves its keys itself once it is pressed or
        // reached with Tab.
        column![
            slider::slider(RANGE, self.volume)
                .step(STEP)
                .label("Volume")
                .show_value()
                .width(320)
                .keymap(self.keymap.clone())
                .on_change(Message::Volume),
            text("Press the slider, then arrow keys step by 5, Home and End jump to the ends, and M mutes.")
                .size(14),
        ]
        .spacing(16)
        .width(320)
        .into()
    }
}
