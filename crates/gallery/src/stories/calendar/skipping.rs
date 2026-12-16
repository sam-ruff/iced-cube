use iced::widget::{column, row, text};
use iced::{Alignment, Element, Length};
use iced_cube::button;
use iced_cube::data::calendar::{self, Entries, Entry, EntryId, Repeat, Tone, calendar, instant};
use iced_cube::primitives::button::Variant;
use jiff::Timestamp;
use jiff::civil::{date, time};
use jiff::tz::TimeZone;

#[derive(Debug, Clone)]
pub enum Message {
    Calendar(calendar::Event),
    Skip,
    Restore,
}

#[derive(Debug)]
pub struct Example {
    calendar: calendar::State,
}

/// A time in June 2026.
fn at(day: i8, hour: i8, minute: i8) -> Timestamp {
    instant(date(2026, 6, day), time(hour, minute, 0, 0), &TimeZone::UTC)
}

impl Default for Example {
    fn default() -> Self {
        let entries = Entries::utc().with([
            // Every Tuesday, without the third one.
            Entry::new(EntryId(1), "Review", at(2, 10, 0), at(2, 11, 0))
                .tone(Tone::Success)
                .repeat(Repeat::weekly())
                .skip(2),
            // Four Fridays. The skipped one still counts as one of the four.
            Entry::new(EntryId(2), "Demo", at(5, 15, 0), at(5, 16, 0))
                .repeat(Repeat::weekly().count(4))
                .skip(1),
            // Happens once, so there is nothing of it to skip.
            Entry::new(EntryId(3), "Dentist", at(24, 14, 0), at(24, 15, 0)).tone(Tone::Neutral),
        ]);

        Self {
            calendar: calendar::State::new(date(2026, 6, 18)).with_entries(entries),
        }
    }
}

impl Example {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Calendar(event) => {
                let _ = self.calendar.update(event);
            }
            // The selection says which occurrence is meant, and its index
            // is the number to skip.
            Message::Skip => {
                let Some(occurrence) = self.calendar.selected_occurrence() else {
                    return;
                };
                let Some(entry) = self.repeating_selection() else {
                    return;
                };
                let without = entry.clone().skip(occurrence.index);
                let _ = self.calendar.update(calendar::Event::Insert(without));
            }
            Message::Restore => {
                let restored: Vec<Entry> = self
                    .calendar
                    .entries()
                    .iter()
                    .map(|entry| entry.clone().skipping([]))
                    .collect();
                for entry in restored {
                    let _ = self.calendar.update(calendar::Event::Insert(entry));
                }
            }
        }
    }

    /// The selected entry, if it repeats: only a series has an occurrence
    /// to skip.
    fn repeating_selection(&self) -> Option<&Entry> {
        let entry = self.calendar.selected_entry()?;
        entry.repeat_of().map(|_| entry)
    }

    pub fn view(&self) -> Element<'_, Message> {
        let skip = self.repeating_selection().map(|_| Message::Skip);
        let skipped = self
            .calendar
            .entries()
            .iter()
            .any(|entry| !entry.skipped_of().is_empty());
        // The row wraps, so the buttons drop under the words on a phone.
        let controls = row![
            text("Select an occurrence, then:"),
            button("Skip this one").on_press_maybe(skip),
            button("Restore all")
                .variant(Variant::Outline)
                .on_press_maybe(skipped.then_some(Message::Restore)),
        ]
        .spacing(8)
        .align_y(Alignment::Center)
        .wrap();

        column![
            controls,
            calendar(&self.calendar)
                .hours(8..18)
                .height(Length::Fill)
                .on_event(Message::Calendar),
        ]
        .spacing(12)
        .into()
    }
}
