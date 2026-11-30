use std::time::Duration;

use iced::widget::{column, text};
use iced::{Element, Length};
use iced_cube::data::timeline::{self, Span, Tone, lane};

/// Each step's name, outcome and when it began, in seconds. The run waits
/// on a slow export for over ten minutes in the middle.
const STEPS: [(&str, Tone, u64); 10] = [
    ("Launch", Tone::Neutral, 0),
    ("Open project", Tone::Neutral, 2),
    ("Start export", Tone::Neutral, 3),
    ("Change filter", Tone::Neutral, 5),
    ("Export done", Tone::Success, 640),
    ("Open report", Tone::Neutral, 642),
    ("Check totals", Tone::Warning, 645),
    ("Fix totals", Tone::Neutral, 648),
    ("Save", Tone::Success, 650),
    ("Close", Tone::Neutral, 652),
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
        let (name, _, _) = STEPS[self.current];
        column![
            timeline::timeline(STEPS.map(|(_, tone, _)| tone), self.current)
                .times(STEPS.map(|(_, _, at)| Duration::from_secs(at)))
                .compress_gaps(Duration::from_secs(3))
                .ruler(true)
                .lane(lane("Export", [Span::new(2, 4).tone(Tone::Success)]))
                .label_width(56.0)
                .on_select(Message::Step),
            text(format!(
                "Step {} of {}: {name}",
                self.current + 1,
                STEPS.len()
            ))
            .size(14),
        ]
        .spacing(12)
        .width(Length::Fill)
        .max_width(520)
        .into()
    }
}
