use iced::widget::{column, container, text};
use iced::{Element, Length, Subscription};
use iced_cube::keys;
use iced_cube::layout::accordion::{self, Mode, State, accordion, app_keymap};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Topic {
    Install,
    Configure,
    Upgrade,
}

const TOPICS: [Topic; 3] = [Topic::Install, Topic::Configure, Topic::Upgrade];

#[derive(Debug, Clone)]
pub enum Message {
    Accordion(accordion::Event<Topic>),
    Key(keys::Event),
}

#[derive(Debug)]
pub struct Example {
    sections: State<Topic>,
}

impl Default for Example {
    fn default() -> Self {
        Self {
            sections: State::new(Mode::Multiple).with_open(Topic::Install),
        }
    }
}

impl Example {
    pub fn update(&mut self, message: Message) {
        let events = match message {
            Message::Accordion(event) => vec![event],
            // Keys a pressed or focused header uses never arrive here.
            Message::Key(key) => self.sections.key_events(&app_keymap(), &TOPICS, &key),
        };
        for event in events {
            let _ = self.sections.update(event);
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let answer = |body| text(body).size(14);

        container(
            column![
                accordion(&self.sections)
                    .item(
                        Topic::Install,
                        "Install",
                        answer("Download the package and run the installer."),
                    )
                    .item(
                        Topic::Configure,
                        "Configure",
                        answer("Settings live in one file next to the app."),
                    )
                    .item(
                        Topic::Upgrade,
                        "Upgrade",
                        answer("Install the new version over the old one."),
                    )
                    .on_event(Message::Accordion),
                text("Press a heading, then Up, Down, Home and End move between headings and Enter opens one. Ctrl+Shift+Down and Ctrl+Shift+Up open and close them all from anywhere.")
                    .size(14),
            ]
            .spacing(12),
        )
        .width(Length::Fill)
        .max_width(440)
        .into()
    }

    pub fn subscription(&self) -> Subscription<Message> {
        keys::subscription().map(Message::Key)
    }
}
