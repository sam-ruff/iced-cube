use iced::widget::{column, text};
use iced::{Element, Length};
use iced_cube::keys::{Chord, Keymap};
use iced_cube::primitives::toggle_group::{
    self, Action, Event, State, Variant, item, toggle_group,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Range {
    Day,
    Week,
    Month,
    Year,
}

#[derive(Debug, Clone)]
pub enum Message {
    Range(Event<Range>),
}

#[derive(Debug)]
pub struct Example {
    range: State<Range>,
    keymap: Keymap<Action>,
}

impl Default for Example {
    fn default() -> Self {
        let range = State::single([
            item(Range::Day, "Day"),
            item(Range::Week, "Week"),
            item(Range::Month, "Month"),
            item(Range::Year, "Year"),
        ]);
        Self {
            range: range.with_selected([Range::Week]).required(true),
            keymap: toggle_group::default_keymap()
                .bind(Chord::character('l'), Action::Next)
                .bind(Chord::character('h'), Action::Previous),
        }
    }
}

impl Example {
    pub fn update(&mut self, message: Message) {
        let Message::Range(event) = message;
        let _ = self.range.update(event);
    }

    pub fn view(&self) -> Element<'_, Message> {
        // The group resolves its keys itself once it is pressed or reached
        // with Tab.
        column![
            toggle_group(&self.range)
                .variant(Variant::Outline)
                .keymap(self.keymap.clone())
                .on_event(Message::Range),
            text("Press the group, then the left and right arrow keys, H and L, or Home and End move the selection.")
                .size(14),
        ]
        .spacing(12)
        .width(Length::Fill)
        .max_width(360)
        .into()
    }
}
