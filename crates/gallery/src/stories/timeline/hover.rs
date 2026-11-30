use iced::widget::{column, text};
use iced::{Element, Length};
use iced_cube::data::timeline::{self, Tone};

const STEPS: [(&str, Tone); 10] = [
    ("Launch", Tone::Neutral),
    ("Sign in", Tone::Success),
    ("Open settings", Tone::Neutral),
    ("Change theme", Tone::Neutral),
    ("Save", Tone::Warning),
    ("Retry save", Tone::Success),
    ("Open inbox", Tone::Neutral),
    ("Archive", Tone::Destructive),
    ("Undo", Tone::Success),
    ("Sign out", Tone::Neutral),
];

#[derive(Debug, Clone)]
pub enum Message {
    Step(usize),
    Hover(Option<usize>),
}

#[derive(Debug, Default)]
pub struct Example {
    current: usize,
    preview: Option<usize>,
}

impl Example {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Step(step) => self.current = step,
            Message::Hover(step) => self.preview = step,
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let shown = self.preview.unwrap_or(self.current);
        let (name, _) = STEPS[shown];
        let status = match self.preview {
            Some(_) => format!("Previewing step {}: {name}", shown + 1),
            None => format!("Step {}: {name}", shown + 1),
        };
        column![
            timeline::timeline(STEPS.map(|(_, tone)| tone), self.current)
                .on_select(Message::Step)
                .on_hover(Message::Hover),
            text(status).size(14),
        ]
        .spacing(12)
        .width(Length::Fill)
        .max_width(480)
        .into()
    }
}
