use std::time::Duration;

use iced::widget::{column, text};
use iced::{Element, Length};
use iced_cube::data::timeline::{self, Tone};

/// Each step's name, outcome and when it began, in milliseconds.
const STEPS: [(&str, Tone, u64); 9] = [
    ("Launch", Tone::Neutral, 0),
    ("Sign in", Tone::Success, 420),
    ("Open inbox", Tone::Neutral, 1_900),
    ("Search", Tone::Neutral, 2_050),
    ("Type query", Tone::Neutral, 2_200),
    ("Open message", Tone::Success, 4_800),
    ("Attach file", Tone::Warning, 5_100),
    ("Send", Tone::Destructive, 7_600),
    ("Retry", Tone::Success, 8_300),
];

#[derive(Debug, Clone)]
pub enum Message {
    Step(usize),
}

#[derive(Debug, Default)]
pub struct Example {
    current: usize,
}

impl Example {
    pub fn update(&mut self, message: Message) {
        let Message::Step(step) = message;
        self.current = step;
    }

    pub fn view(&self) -> Element<'_, Message> {
        let (name, _, at) = STEPS[self.current];
        column![
            timeline::timeline(STEPS.map(|(_, tone, _)| tone), self.current)
                .times(STEPS.map(|(_, _, at)| Duration::from_millis(at)))
                .end(Duration::from_millis(9_000))
                .ruler(true)
                .on_select(Message::Step),
            text(format!(
                "Step {} of {}: {name}, at {:.2} s",
                self.current + 1,
                STEPS.len(),
                at as f64 / 1000.0
            ))
            .size(14),
        ]
        .spacing(12)
        .width(Length::Fill)
        .max_width(480)
        .into()
    }
}
