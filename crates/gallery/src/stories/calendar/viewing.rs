use iced::widget::container;
use iced::{Color, Element, color};
use iced_cube::button;
use iced_cube::data::calendar::editor::{self, editor};
use iced_cube::data::calendar::{
    self, Entries, Entry, EntryId, Output, Repeat, View, calendar, instant,
};
use iced_cube::overlay::dialog::dialog;
use jiff::Timestamp;
use jiff::civil::{date, time};
use jiff::tz::TimeZone;

#[derive(Debug, Clone)]
pub enum Message {
    Calendar(calendar::Event),
    Close,
}

#[derive(Debug)]
pub struct Example {
    calendar: calendar::State,
    /// The entry on show, which the user may look at but not change.
    viewing: Option<editor::State>,
}

/// A time in June 2026.
fn at(day: i8, hour: i8, minute: i8) -> Timestamp {
    instant(date(2026, 6, day), time(hour, minute, 0, 0), &TimeZone::UTC)
}

/// The colour of a calendar shared with the user, as the app holds it.
const SHARED: Color = color!(0x8e24aa);

impl Default for Example {
    fn default() -> Self {
        let board = Entry::new(EntryId(1), "Board meeting", at(18, 11, 0), at(18, 12, 30))
            .colour(SHARED)
            .repeat(Repeat::weekly().interval(2).count(6))
            .location("Room 4")
            .notes("Quarterly figures, then the hiring plan.");
        let review =
            Entry::new(EntryId(2), "Design review", at(16, 14, 0), at(16, 15, 0)).colour(SHARED);
        // Entries can be opened, but nothing is created, dragged or removed.
        let calendar = calendar::State::new(date(2026, 6, 18))
            .with_entries(Entries::utc().with([board.clone(), review]))
            .with_view(View::Week)
            .read_only();
        Self {
            // Opens with the board meeting showing, as after opening it.
            viewing: Some(view_of(&board, &calendar)),
            calendar,
        }
    }
}

/// The read-only form for `entry`, its colour named after its calendar.
fn view_of(entry: &Entry, calendar: &calendar::State) -> editor::State {
    editor::State::edit(entry, calendar.time_zone()).with_colour_label("Team")
}

impl Example {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Calendar(event) => {
                if let Some(Output::Opened { entry, .. }) = self.calendar.update(event) {
                    self.viewing = self
                        .calendar
                        .entries()
                        .get(entry)
                        .map(|entry| view_of(entry, &self.calendar));
                }
            }
            Message::Close => self.viewing = None,
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let base = container(
            calendar(&self.calendar)
                .hours(9..17)
                .on_event(Message::Calendar),
        )
        .padding(24);
        let Some(form) = &self.viewing else {
            return dialog(base).into();
        };

        dialog(base)
            .open(true)
            .title("Shared calendar")
            .width(420.0)
            .body(editor(form).read_only(true))
            .on_dismiss(Message::Close)
            .action(button("Close").on_press(Message::Close))
            .into()
    }
}
