use iced::{Color, Element, color};
use iced_cube::data::calendar::{
    self, Emphasis, Entries, Entry, EntryId, Selection, View, calendar, instant,
};
use jiff::Timestamp;
use jiff::civil::{date, time};
use jiff::tz::TimeZone;

#[derive(Debug, Clone)]
pub enum Message {
    Calendar(calendar::Event),
}

#[derive(Debug)]
pub struct Example {
    calendar: calendar::State,
}

/// A time in June 2026.
fn at(day: i8, hour: i8, minute: i8) -> Timestamp {
    instant(date(2026, 6, day), time(hour, minute, 0, 0), &TimeZone::UTC)
}

/// The colours of the app's calendars, as its own data holds them.
const WORK: Color = color!(0x0f766e);
const HOME: Color = color!(0xf6bf26);
const SHARED: Color = color!(0x8e24aa);

impl Default for Example {
    fn default() -> Self {
        let entries = Entries::utc().with([
            Entry::new(EntryId(1), "Stand-up", at(16, 9, 0), at(16, 9, 30)).colour(WORK),
            Entry::new(EntryId(2), "Planning", at(16, 10, 0), at(16, 12, 0)).colour(WORK),
            Entry::new(EntryId(3), "Dentist", at(17, 13, 0), at(17, 14, 0)).colour(HOME),
            Entry::new(EntryId(4), "Design review", at(18, 14, 0), at(18, 15, 30))
                .colour(SHARED)
                .emphasis(Emphasis::Outlined),
            Entry::new(EntryId(5), "School run", at(18, 15, 30), at(18, 16, 30)).colour(HOME),
            Entry::new(EntryId(6), "Focus time", at(19, 9, 0), at(19, 11, 0))
                .colour(WORK)
                .emphasis(Emphasis::Hatched),
            // White would vanish on a light page, so it is drawn just dark
            // enough to see; on a dark page it stays white.
            Entry::new(EntryId(9), "Gym", at(20, 10, 0), at(20, 11, 0)).colour(Color::WHITE),
            Entry::all_day(EntryId(7), "Holiday", date(2026, 6, 15), date(2026, 6, 16))
                .colour(HOME),
            Entry::all_day(
                EntryId(8),
                "Team offsite",
                date(2026, 6, 18),
                date(2026, 6, 19),
            )
            .colour(SHARED),
        ]);

        Self {
            calendar: calendar::State::at(at(18, 10, 20), entries)
                .with_view(View::Week)
                // Selected, so it is drawn filled with its colour.
                .with_selection(Selection::Entry {
                    entry: EntryId(3),
                    start: at(17, 13, 0),
                }),
        }
    }
}

impl Example {
    pub fn update(&mut self, message: Message) {
        let Message::Calendar(event) = message;
        let _ = self.calendar.update(event);
    }

    pub fn view(&self) -> Element<'_, Message> {
        calendar(&self.calendar)
            .hours(9..17)
            .hour_height(36.0)
            .on_event(Message::Calendar)
            .into()
    }
}
