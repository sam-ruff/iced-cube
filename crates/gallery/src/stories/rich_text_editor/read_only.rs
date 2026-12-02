use iced::widget::{column, text};
use iced::{Element, Length};
use iced_cube::rich_text_editor::{Content, rich_text_editor};
use iced_cube::theme::{semibold, text_size};

#[derive(Debug, Clone)]
pub enum Message {
    Open(String),
}

#[derive(Debug)]
pub struct Example {
    notes: Content,
    opened: Option<String>,
}

impl Default for Example {
    fn default() -> Self {
        Self {
            notes: Content::with_markdown(
                "## Agenda\n\n- Review last sprint\n- **Pick the goal**\n- Capacity check\n\n\
                 Close finished tickets on the [board](https://example.com/board) first.",
            ),
            opened: None,
        }
    }
}

impl Example {
    pub fn update(&mut self, message: Message) {
        let Message::Open(address) = message;
        self.opened = Some(address);
    }

    pub fn view(&self) -> Element<'_, Message> {
        let opened = match &self.opened {
            Some(address) => format!("Opened {address}"),
            None => "Click the link to open it".to_owned(),
        };
        column![
            text("Notes").size(text_size::SM).font(semibold()),
            rich_text_editor(&self.notes)
                .read_only(true)
                .on_link(Message::Open),
            text(opened).size(text_size::XS),
        ]
        .spacing(8)
        .width(Length::Fixed(420.0))
        .into()
    }
}
