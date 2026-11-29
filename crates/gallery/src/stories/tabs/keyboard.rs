use iced::widget::{column, text};
use iced::{Element, Length};
use iced_cube::navigation::tabs::{Event, State, tab, tabs};

#[derive(Debug, Clone)]
pub enum Message {
    Tabs(Event<u8>),
}

#[derive(Debug)]
pub struct Example {
    tabs: State<u8>,
}

impl Default for Example {
    fn default() -> Self {
        Self {
            tabs: State::new([
                tab(1, "Step one"),
                tab(2, "Step two").disabled(true),
                tab(3, "Step three"),
                tab(4, "Step four"),
            ]),
        }
    }
}

impl Example {
    pub fn update(&mut self, message: Message) {
        let Message::Tabs(event) = message;
        let _ = self.tabs.update(event);
    }

    pub fn view(&self) -> Element<'_, Message> {
        // The tabs resolve their keys themselves once they are pressed or
        // reached with Tab.
        column![
            tabs(&self.tabs).on_event(Message::Tabs),
            text("Press a tab, then arrow keys or Ctrl+Tab move between tabs. Home and End jump to the ends.")
                .size(14),
        ]
        .spacing(16)
        .width(Length::Fixed(460.0))
        .into()
    }
}
