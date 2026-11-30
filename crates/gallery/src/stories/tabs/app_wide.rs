use iced::widget::{column, text};
use iced::{Element, Length, Subscription};
use iced_cube::input;
use iced_cube::keys::{self, Chord, Keymap};
use iced_cube::navigation::tabs::{Action, Event, State, app_keymap, tab, tabs};

#[derive(Debug, Clone)]
pub enum Message {
    Tabs(Event<u8>),
    Key(keys::Event),
    Note(String),
}

#[derive(Debug)]
pub struct Example {
    tabs: State<u8>,
    keymap: Keymap<Action>,
    note: String,
}

impl Default for Example {
    fn default() -> Self {
        // Browsers keep Ctrl+Tab for their own tabs, so the example adds
        // chords that reach the page.
        let keymap = app_keymap()
            .bind(Chord::character(']').ctrl(), Action::Next)
            .bind(Chord::character('[').ctrl(), Action::Previous);
        Self {
            tabs: State::new([tab(1, "Inbox"), tab(2, "Drafts"), tab(3, "Sent")]),
            keymap,
            note: String::new(),
        }
    }
}

impl Example {
    pub fn update(&mut self, message: Message) {
        let event = match message {
            Message::Tabs(event) => Some(event),
            Message::Key(key) => self.tabs.key_event(&self.keymap, &key),
            Message::Note(note) => {
                self.note = note;
                None
            }
        };
        if let Some(event) = event {
            let _ = self.tabs.update(event);
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        column![
            tabs(&self.tabs).on_event(Message::Tabs),
            input("Type here, then press Ctrl+]", &self.note).on_input(Message::Note),
            text("Ctrl+] and Ctrl+[ switch tabs from anywhere, as Ctrl+Tab and Ctrl+Shift+Tab do on the desktop.").size(14),
        ]
        .spacing(16)
        .width(Length::Fill)
        .max_width(460)
        .into()
    }

    pub fn subscription(&self) -> Subscription<Message> {
        keys::subscription().map(Message::Key)
    }
}
