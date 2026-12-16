//! Calendar entries and the collection that holds them.

use std::collections::BTreeSet;

use iced::Color;
use jiff::civil::Date;
use jiff::tz::TimeZone;
use jiff::{SignedDuration, Timestamp};

use super::repeat::{self, Repeat};
use crate::icon::Glyph;

/// Identifies an entry. The app chooses the number, usually its own
/// record id, or takes a free one from [`Entries::next_id`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EntryId(pub u64);

/// The colour of an entry, taken from the theme's tokens.
pub use crate::theme::Tone;

/// What an entry is drawn in: one of the theme's tones, or a colour the
/// app chose for it, such as the colour of the calendar it belongs to.
/// Every view derives the same washes, outlines and stripes from either.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Paint {
    Tone(Tone),
    /// Drawn opaque, whatever its alpha.
    Colour(Color),
}

impl Default for Paint {
    fn default() -> Self {
        Paint::Tone(Tone::default())
    }
}

impl From<Tone> for Paint {
    fn from(tone: Tone) -> Self {
        Paint::Tone(tone)
    }
}

impl From<Color> for Paint {
    fn from(colour: Color) -> Self {
        Paint::Colour(colour)
    }
}

/// A colour compared by its bits, so an [`Entry`] holding one stays `Eq`.
#[derive(Debug, Clone, Copy)]
struct Custom(Color);

impl PartialEq for Custom {
    fn eq(&self, other: &Self) -> bool {
        let bits = |colour: Color| [colour.r, colour.g, colour.b, colour.a].map(f32::to_bits);
        bits(self.0) == bits(other.0)
    }
}

impl Eq for Custom {}

pub use super::rules::{When, add_days, date_of, instant, midnight, next_day};

/// How strongly an entry is drawn, to show its status at a glance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Emphasis {
    /// A wash of its tone with a solid stripe.
    #[default]
    Solid,
    /// A border in its tone on no fill, such as for a tentative or
    /// unanswered invitation.
    Outlined,
    /// Its title struck through, such as for a declined invitation.
    Struck,
    /// Drawn faintly, such as for something cancelled.
    Faded,
    /// Diagonal stripes in its tone, such as for private or busy time.
    Hatched,
}

impl Emphasis {
    pub const ALL: [Emphasis; 5] = [
        Emphasis::Solid,
        Emphasis::Outlined,
        Emphasis::Struck,
        Emphasis::Faded,
        Emphasis::Hatched,
    ];
}

/// What few entries have: an icon with what it means, and occurrences
/// left out.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct Extras {
    glyph: Option<Glyph>,
    label: Option<String>,
    /// Occurrences that do not happen, counted from the first as 0.
    skipped: BTreeSet<u32>,
}

/// Something on the calendar: a meeting, a deadline, a holiday.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    id: EntryId,
    title: String,
    when: When,
    tone: Tone,
    colour: Option<Custom>,
    tag: Option<String>,
    repeat: Option<Repeat>,
    location: Option<String>,
    notes: Option<String>,
    /// Boxed, as most entries have none and events carry entries by value.
    extras: Option<Box<Extras>>,
    emphasis: Emphasis,
    locked: bool,
    movable: bool,
    removable: bool,
}

/// `text` without the space around it, or `None` when nothing is left.
fn filled(text: String) -> Option<String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return None;
    }
    Some(trimmed.to_owned())
}

impl Entry {
    /// A timed entry from `start` up to `end`.
    pub fn new(id: EntryId, title: impl Into<String>, start: Timestamp, end: Timestamp) -> Self {
        Self::at(id, title, When::timed(start, end))
    }

    /// An entry covering whole days, `first` to `last` inclusive.
    pub fn all_day(id: EntryId, title: impl Into<String>, first: Date, last: Date) -> Self {
        Self::at(id, title, When::all_day(first, last))
    }

    /// An entry covering `when`.
    pub fn at(id: EntryId, title: impl Into<String>, when: When) -> Self {
        Self {
            id,
            title: title.into(),
            when,
            tone: Tone::default(),
            colour: None,
            tag: None,
            repeat: None,
            location: None,
            notes: None,
            extras: None,
            emphasis: Emphasis::Solid,
            locked: false,
            movable: true,
            removable: true,
        }
    }

    /// A small glyph in the muted text colour, drawn before the time or
    /// title in every view and never cut off, such as a mail icon for an
    /// unanswered invitation.
    pub fn icon(mut self, glyph: Glyph) -> Self {
        self.extras.get_or_insert_default().glyph = Some(glyph);
        self
    }

    /// What the icon means, shown as a tooltip on it, such as "Team
    /// entry". Blank text clears it.
    pub fn icon_label(mut self, label: impl Into<String>) -> Self {
        self.extras.get_or_insert_default().label = filled(label.into());
        self
    }

    pub fn icon_label_of(&self) -> Option<&str> {
        self.extras.as_ref()?.label.as_deref()
    }

    pub fn emphasis(mut self, emphasis: Emphasis) -> Self {
        self.emphasis = emphasis;
        self
    }

    /// A locked entry can be selected and opened, but the calendar's own
    /// gestures and shortcuts never move, resize or remove it. The app
    /// can still change it with [`Event::Insert`](super::Event::Insert).
    /// It is both not [`movable`](Entry::movable) and not
    /// [`removable`](Entry::removable), whatever those are set to.
    pub fn locked(mut self, locked: bool) -> Self {
        self.locked = locked;
        self
    }

    /// Whether the calendar's own drags and shortcuts may move or resize
    /// the entry: dragging it in any view, its edges in the hours, and
    /// [`Event::Reschedule`](super::Event::Reschedule) and
    /// [`Event::MoveDays`](super::Event::MoveDays). On by default. Turning
    /// it off leaves the entry removable, such as for an invitation that
    /// can be deleted but not rescheduled.
    pub fn movable(mut self, movable: bool) -> Self {
        self.movable = movable;
        self
    }

    /// Whether the calendar's Delete shortcut and
    /// [`Event::Delete`](super::Event::Delete) may remove the entry. On by
    /// default. Turning it off leaves the entry movable. The app can still
    /// remove it with [`Event::Remove`](super::Event::Remove).
    pub fn removable(mut self, removable: bool) -> Self {
        self.removable = removable;
        self
    }

    /// Where the entry takes place. Blank text clears it.
    pub fn location(mut self, location: impl Into<String>) -> Self {
        self.location = filled(location.into());
        self
    }

    /// Free text kept with the entry exactly as given, which may run over
    /// several lines. Blank text clears it.
    pub fn notes(mut self, notes: impl Into<String>) -> Self {
        let notes = notes.into();
        self.notes = (!notes.trim().is_empty()).then_some(notes);
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// A colour of the app's own, such as the colour of the calendar the
    /// entry belongs to, drawn instead of its [`Tone`] in every view and
    /// theme. Its alpha is ignored, a colour too close to the background
    /// to see is moved until its marks show, and text on it is kept
    /// readable; see [`style::paint`](super::style::paint). `None` goes
    /// back to the tone.
    pub fn colour(mut self, colour: impl Into<Option<Color>>) -> Self {
        self.colour = colour.into().map(Custom);
        self
    }

    /// A label that triggers can be limited to, such as `"work"`. See
    /// [`Scope::Tagged`](super::schedule::Scope::Tagged).
    pub fn tag(mut self, tag: impl Into<String>) -> Self {
        self.tag = Some(tag.into());
        self
    }

    /// Makes the entry repeat. Every occurrence keeps the length of the
    /// first. The occurrences it [skips](Entry::skip) are numbered by the
    /// rule's steps, so they are forgotten when the frequency or the
    /// interval changes, and kept when only its end or its day of the
    /// month does.
    pub fn repeat(self, repeat: Repeat) -> Self {
        self.repeating(Some(repeat))
    }

    /// Leaves out occurrence `index` of a repeating entry, counting the
    /// first as 0. Any number can be left out. One is not drawn and sets
    /// off no trigger, and still counts towards a repeat that ends after
    /// a number of occurrences. An entry that does not repeat keeps the
    /// number and ignores it until it is given a repeat.
    pub fn skip(mut self, index: u32) -> Self {
        self.extras.get_or_insert_default().skipped.insert(index);
        self
    }

    /// Replaces the occurrences left out with these, so an empty list
    /// brings every one back. See [`skip`](Entry::skip).
    pub fn skipping(mut self, indices: impl IntoIterator<Item = u32>) -> Self {
        let skipped: BTreeSet<u32> = indices.into_iter().collect();
        if skipped.is_empty() && self.skipped_of().is_empty() {
            return self;
        }
        self.extras.get_or_insert_default().skipped = skipped;
        self.without_empty_extras()
    }

    /// Sets or clears the repeat, for the entry form. The occurrences left
    /// out are numbered by the rule's steps, so they are forgotten when a
    /// rule gives way to one that steps differently or to none. An entry
    /// that did not repeat keeps any it was given.
    pub(super) fn repeating(mut self, repeat: Option<Repeat>) -> Self {
        let step = |repeat: Repeat| (repeat.frequency(), repeat.every());
        let stepped = self
            .repeat
            .is_some_and(|was| Some(step(was)) != repeat.map(step));
        self.repeat = repeat;
        if !stepped {
            return self;
        }
        self.skipping([])
    }

    /// Two entries that differ only in holding nothing extra or an empty
    /// box of extras would not be equal, so an empty box is dropped.
    fn without_empty_extras(mut self) -> Self {
        if self.extras.as_deref() == Some(&Extras::default()) {
            self.extras = None;
        }
        self
    }

    /// Replaces the title.
    pub fn titled(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    /// Moves the entry. A repeating entry moves as a whole, since `when` is
    /// its first occurrence.
    pub fn rescheduled(mut self, when: When) -> Self {
        self.when = when;
        self
    }

    pub fn id(&self) -> EntryId {
        self.id
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    /// When the entry, or its first occurrence, happens.
    pub fn when(&self) -> When {
        self.when
    }

    pub fn tone_of(&self) -> Tone {
        self.tone
    }

    /// The colour set with [`colour`](Entry::colour), if any.
    pub fn colour_of(&self) -> Option<Color> {
        self.colour.map(|custom| custom.0)
    }

    /// What the entry is drawn in: its colour when it has one, otherwise
    /// its tone.
    pub fn paint_of(&self) -> Paint {
        self.colour_of()
            .map_or(Paint::Tone(self.tone), Paint::Colour)
    }

    pub fn tag_of(&self) -> Option<&str> {
        self.tag.as_deref()
    }

    pub fn repeat_of(&self) -> Option<Repeat> {
        self.repeat
    }

    /// The occurrences left out with [`skip`](Entry::skip), counted from
    /// the first as 0.
    pub fn skipped_of(&self) -> &BTreeSet<u32> {
        static NONE: BTreeSet<u32> = BTreeSet::new();
        self.extras.as_ref().map_or(&NONE, |extras| &extras.skipped)
    }

    /// Whether occurrence `index` is left out. Never for an entry that
    /// does not repeat.
    pub fn skips(&self, index: u32) -> bool {
        self.repeat.is_some() && self.skipped_of().contains(&index)
    }

    pub fn location_of(&self) -> Option<&str> {
        self.location.as_deref()
    }

    pub fn notes_of(&self) -> Option<&str> {
        self.notes.as_deref()
    }

    pub fn is_all_day(&self) -> bool {
        self.when.is_all_day()
    }

    pub fn icon_of(&self) -> Option<Glyph> {
        self.extras.as_ref()?.glyph
    }

    pub fn emphasis_of(&self) -> Emphasis {
        self.emphasis
    }

    pub fn is_locked(&self) -> bool {
        self.locked
    }

    /// Whether the entry may be moved or resized: it is
    /// [`movable`](Entry::movable) and not [`locked`](Entry::locked).
    pub fn is_movable(&self) -> bool {
        self.movable && !self.locked
    }

    /// Whether the entry may be removed: it is
    /// [`removable`](Entry::removable) and not [`locked`](Entry::locked).
    pub fn is_removable(&self) -> bool {
        self.removable && !self.locked
    }
}

/// One time an entry happens. An entry that does not repeat has a single
/// occurrence with index 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Occurrence {
    pub entry: EntryId,
    /// Which repetition this is, counted from 0.
    pub index: u32,
    pub start: Timestamp,
    /// The instant the occurrence stops at, which is not part of it.
    pub end: Timestamp,
    pub all_day: bool,
}

impl Occurrence {
    pub fn duration(&self) -> SignedDuration {
        self.end.duration_since(self.start)
    }

    /// The first and last calendar dates the occurrence touches.
    pub fn dates(&self, time_zone: &TimeZone) -> (Date, Date) {
        let first = date_of(self.start, time_zone);
        if self.end <= self.start {
            return (first, first);
        }
        let last_instant = self
            .end
            .saturating_sub(SignedDuration::from_nanos(1))
            .unwrap_or(self.end);
        (first, date_of(last_instant, time_zone).max(first))
    }
}

/// A span the user asked for by clicking or dragging on empty space. The
/// app turns it into an [`Entry`], usually after asking for a title.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Draft {
    pub when: When,
}

/// What happened to an entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Change {
    Created,
    Updated,
    Removed,
}

impl Change {
    pub const ALL: [Change; 3] = [Change::Created, Change::Updated, Change::Removed];
}

/// A change made to [`Entries`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Changed {
    pub change: Change,
    /// The entry as it is now, or as it was when removed.
    pub entry: Entry,
    /// The entry before an update.
    pub before: Option<Entry>,
}

/// The entries of a calendar and the time zone they are shown in.
///
/// Two collections are equal when they hold the same entries in the same
/// time zone, whatever ids they have handed out.
#[derive(Debug, Clone)]
pub struct Entries {
    items: Vec<Entry>,
    time_zone: TimeZone,
    /// One more than the highest id ever held, kept after removals.
    next: u64,
}

impl PartialEq for Entries {
    fn eq(&self, other: &Self) -> bool {
        self.items == other.items && self.time_zone == other.time_zone
    }
}

impl Eq for Entries {}

impl Default for Entries {
    fn default() -> Self {
        Self::utc()
    }
}

impl Entries {
    /// An empty collection shown in `time_zone`.
    pub fn new(time_zone: TimeZone) -> Self {
        Self {
            items: Vec::new(),
            time_zone,
            next: 0,
        }
    }

    /// An empty collection shown in UTC.
    pub fn utc() -> Self {
        Self::new(TimeZone::UTC)
    }

    /// An empty collection shown in the system's time zone, or UTC when
    /// the system does not say.
    pub fn system() -> Self {
        Self::new(TimeZone::system())
    }

    /// Adds entries while building. An entry with an id already present
    /// replaces the earlier one.
    pub fn with(mut self, entries: impl IntoIterator<Item = Entry>) -> Self {
        for entry in entries {
            let _ = self.insert(entry);
        }
        self
    }

    pub fn time_zone(&self) -> &TimeZone {
        &self.time_zone
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &Entry> {
        self.items.iter()
    }

    pub fn get(&self, id: EntryId) -> Option<&Entry> {
        self.items.iter().find(|entry| entry.id == id)
    }

    /// An id no entry in this collection has ever used, including entries
    /// since removed, so ids kept outside the calendar never point at a
    /// different entry. Ids only go up.
    pub fn next_id(&self) -> EntryId {
        EntryId(self.next)
    }

    /// Adds `entry`, or replaces the entry with the same id. Returns what
    /// changed, or `None` when an identical entry was already there.
    pub fn insert(&mut self, entry: Entry) -> Option<Changed> {
        self.next = self.next.max(entry.id.0.saturating_add(1));
        let Some(existing) = self.items.iter_mut().find(|item| item.id == entry.id) else {
            self.items.push(entry.clone());
            return Some(Changed {
                change: Change::Created,
                entry,
                before: None,
            });
        };
        if *existing == entry {
            return None;
        }
        let before = std::mem::replace(existing, entry.clone());
        Some(Changed {
            change: Change::Updated,
            entry,
            before: Some(before),
        })
    }

    /// Removes the entry with `id`, if there is one.
    pub fn remove(&mut self, id: EntryId) -> Option<Changed> {
        let index = self.items.iter().position(|entry| entry.id == id)?;
        Some(Changed {
            change: Change::Removed,
            entry: self.items.remove(index),
            before: None,
        })
    }

    /// The calendar date of `instant` in the collection's time zone.
    pub fn date_of(&self, instant: Timestamp) -> Date {
        date_of(instant, &self.time_zone)
    }

    /// Midnight at the start of `date` in the collection's time zone.
    pub fn midnight(&self, date: Date) -> Timestamp {
        midnight(date, &self.time_zone)
    }

    /// Every occurrence that overlaps the time from `from` up to `to`,
    /// earliest first. Repeating entries are expanded.
    pub fn occurrences(&self, from: Timestamp, to: Timestamp) -> Vec<Occurrence> {
        let mut found: Vec<Occurrence> = self
            .items
            .iter()
            .flat_map(|entry| repeat::occurrences(entry, &self.time_zone, from, to))
            .collect();
        found.sort_by_key(|occurrence| (occurrence.start, occurrence.entry));
        found
    }

    /// Every occurrence that touches a date from `first` to `last`
    /// inclusive.
    pub fn between(&self, first: Date, last: Date) -> Vec<Occurrence> {
        self.occurrences(self.midnight(first), self.midnight(next_day(last)))
    }

    /// Every occurrence that touches `date`.
    pub fn on(&self, date: Date) -> Vec<Occurrence> {
        self.between(date, date)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    fn at(day: i8, hour: i8) -> Timestamp {
        date(2026, 11, day)
            .at(hour, 0, 0, 0)
            .to_zoned_datetime(TimeZone::UTC)
            .map(|zoned| zoned.timestamp())
            .unwrap_or_default()
    }

    fn meeting(id: u64, day: i8, hour: i8) -> Entry {
        Entry::new(EntryId(id), "Meeting", at(day, hour), at(day, hour + 1))
    }

    #[test]
    fn days_are_added_and_stop_at_the_ends_of_time() {
        let day = date(2026, 11, 3);
        assert_eq!(add_days(day, 1), date(2026, 11, 4));
        assert_eq!(add_days(day, -3), date(2026, 10, 31));
        assert_eq!(add_days(day, 0), day);
        assert_eq!(add_days(day, i32::MAX), Date::MAX);
        assert_eq!(add_days(day, i32::MIN), Date::MIN);
        assert_eq!(add_days(Date::MAX, 1), Date::MAX);
        assert_eq!(next_day(date(2026, 12, 31)), date(2027, 1, 1));
    }

    #[test]
    fn spans_are_put_in_order() {
        assert_eq!(
            When::timed(at(3, 10), at(3, 9)),
            When::Timed {
                start: at(3, 9),
                end: at(3, 10)
            }
        );
        assert_eq!(
            When::all_day(date(2026, 11, 5), date(2026, 11, 3)),
            When::AllDay {
                first: date(2026, 11, 3),
                last: date(2026, 11, 5)
            }
        );
    }

    #[test]
    fn whole_days_run_from_midnight_to_the_midnight_after_the_last_day() {
        let when = When::all_day(date(2026, 11, 3), date(2026, 11, 4));
        assert!(when.is_all_day());
        assert_eq!(when.start(&TimeZone::UTC), at(3, 0));
        assert_eq!(when.end(&TimeZone::UTC), at(5, 0));
        assert_eq!(When::day(date(2026, 11, 3)).end(&TimeZone::UTC), at(4, 0));
    }

    #[test]
    fn whole_days_follow_the_time_zone() {
        let Ok(tokyo) = TimeZone::get("Asia/Tokyo") else {
            panic!("the time zone database is bundled for tests");
        };
        let when = When::day(date(2026, 11, 3));
        // Midnight in Tokyo is 15:00 the day before in UTC.
        assert_eq!(when.start(&tokyo), at(2, 15));
        assert_eq!(date_of(at(2, 15), &tokyo), date(2026, 11, 3));
        assert_eq!(date_of(at(2, 14), &tokyo), date(2026, 11, 2));
    }

    #[test]
    fn entry_builder_defaults_and_options() {
        let entry = meeting(1, 3, 9);
        assert_eq!(entry.id(), EntryId(1));
        assert_eq!(entry.title(), "Meeting");
        assert_eq!(entry.tone_of(), Tone::Primary);
        assert_eq!(entry.tag_of(), None);
        assert_eq!(entry.repeat_of(), None);
        assert!(!entry.is_all_day());

        let entry = entry
            .tone(Tone::Warning)
            .tag("work")
            .repeat(Repeat::daily())
            .titled("Review")
            .rescheduled(When::day(date(2026, 11, 9)));
        assert_eq!(entry.tone_of(), Tone::Warning);
        assert_eq!(entry.tag_of(), Some("work"));
        assert_eq!(entry.repeat_of(), Some(Repeat::daily()));
        assert_eq!(entry.title(), "Review");
        assert!(entry.is_all_day());
    }

    #[test]
    fn the_location_is_trimmed_the_notes_kept_and_blank_clears_them() {
        let entry = meeting(1, 3, 9);
        assert_eq!(entry.location_of(), None);
        assert_eq!(entry.notes_of(), None);

        let entry = entry
            .location("  Room 4 ")
            .notes("  Bring the plan\nand the figures\n");
        assert_eq!(entry.location_of(), Some("Room 4"));
        assert_eq!(
            entry.notes_of(),
            Some("  Bring the plan\nand the figures\n")
        );

        let entry = entry.location("   ").notes(" \n ");
        assert_eq!(entry.location_of(), None);
        assert_eq!(entry.notes_of(), None);
    }

    #[test]
    fn insert_reports_created_updated_and_unchanged() {
        let mut entries = Entries::utc();
        let created = entries.insert(meeting(1, 3, 9));
        assert_eq!(created.map(|changed| changed.change), Some(Change::Created));

        assert_eq!(entries.insert(meeting(1, 3, 9)), None);

        let updated = entries.insert(meeting(1, 4, 9));
        let Some(updated) = updated else {
            panic!("a moved entry is an update");
        };
        assert_eq!(updated.change, Change::Updated);
        assert_eq!(updated.before, Some(meeting(1, 3, 9)));
        assert_eq!(updated.entry, meeting(1, 4, 9));
        assert_eq!(entries.len(), 1);
    }

    #[test]
    fn remove_hands_back_the_entry() {
        let mut entries = Entries::utc().with([meeting(1, 3, 9), meeting(2, 4, 9)]);
        let removed = entries.remove(EntryId(1));
        assert_eq!(
            removed.map(|changed| (changed.change, changed.entry)),
            Some((Change::Removed, meeting(1, 3, 9)))
        );
        assert_eq!(entries.remove(EntryId(1)), None);
        assert_eq!(entries.len(), 1);
        assert!(entries.get(EntryId(2)).is_some());
    }

    #[test]
    fn next_id_is_unused() {
        let mut entries = Entries::utc();
        assert!(entries.is_empty());
        assert_eq!(entries.next_id(), EntryId(0));
        let _ = entries.insert(meeting(7, 3, 9));
        assert_eq!(entries.next_id(), EntryId(8));
        let _ = entries.insert(meeting(u64::MAX, 3, 9));
        assert_eq!(entries.next_id(), EntryId(u64::MAX));
    }

    #[test]
    fn a_removed_entry_never_gives_its_id_back() {
        let mut entries = Entries::utc().with([meeting(1, 3, 9), meeting(2, 3, 10)]);
        assert_eq!(entries.next_id(), EntryId(3));
        let _ = entries.remove(EntryId(2));
        assert_eq!(entries.next_id(), EntryId(3), "2 was used");
        let _ = entries.remove(EntryId(1));
        assert_eq!(entries.next_id(), EntryId(3));
        // Collections holding the same entries are equal whatever they handed out.
        assert_eq!(entries, Entries::utc());
    }

    #[test]
    fn icon_emphasis_and_lock_default_off_and_can_be_set() {
        let entry = meeting(1, 3, 9);
        assert_eq!(entry.icon_of(), None);
        assert_eq!(entry.icon_label_of(), None);
        assert_eq!(entry.emphasis_of(), Emphasis::Solid);
        assert!(!entry.is_locked());
        let entry = entry
            .icon(crate::lucide!(Users))
            .icon_label("  Team entry ")
            .emphasis(Emphasis::Outlined)
            .locked(true);
        assert_eq!(entry.icon_of().map(Glyph::name), Some("users"));
        assert_eq!(entry.icon_label_of(), Some("Team entry"));
        assert_eq!(entry.emphasis_of(), Emphasis::Outlined);
        assert!(entry.is_locked());
        assert_eq!(entry.icon_label("").icon_label_of(), None);
        assert_eq!(Emphasis::ALL.len(), 5);
    }

    #[test]
    fn skipped_occurrences_default_to_none_and_can_be_added_or_replaced() {
        let weekly = meeting(1, 3, 9).repeat(Repeat::weekly());
        assert!(weekly.skipped_of().is_empty());
        assert!(!weekly.skips(1));
        let skipping = weekly.clone().skip(1).skip(3).skip(1);
        assert_eq!(
            skipping.skipped_of().iter().copied().collect::<Vec<_>>(),
            vec![1, 3]
        );
        assert!(skipping.skips(1) && skipping.skips(3) && !skipping.skips(2));
        assert_ne!(skipping, weekly);
        let replaced = skipping.skipping([2]);
        assert!(replaced.skips(2) && !replaced.skips(1));
        assert_eq!(replaced.skipping([]), weekly);
        assert_eq!(weekly.clone().skipping([]), weekly);

        // An icon is kept when the last skip goes.
        let marked = weekly.icon(crate::lucide!(Users));
        let cleared = marked.clone().skip(1).skipping([]);
        assert_eq!(cleared, marked);
    }

    #[test]
    fn skips_last_while_the_repeat_steps_the_same_way() {
        let skipping = meeting(1, 3, 9).repeat(Repeat::weekly()).skip(2);
        let ended = skipping.clone().repeating(Some(Repeat::weekly().count(6)));
        assert!(ended.skips(2));
        let moved = skipping
            .clone()
            .rescheduled(When::timed(at(4, 9), at(4, 10)));
        assert!(moved.skips(2));
        let fortnightly = skipping
            .clone()
            .repeating(Some(Repeat::weekly().interval(2)));
        assert!(fortnightly.skipped_of().is_empty());
        let daily = skipping.clone().repeating(Some(Repeat::daily()));
        assert!(daily.skipped_of().is_empty());
        let once = skipping.clone().repeating(None);
        assert!(once.skipped_of().is_empty());

        // The public builder follows the same rule.
        assert!(skipping.clone().repeat(Repeat::weekly().count(6)).skips(2));
        assert!(skipping.repeat(Repeat::daily()).skipped_of().is_empty());
        // A skip given before the repeat waits for it.
        let early = meeting(1, 3, 9).skip(2);
        assert!(!early.skips(2));
        assert!(early.repeat(Repeat::weekly()).skips(2));
    }

    #[test]
    fn moving_and_removing_default_on_and_a_lock_turns_both_off() {
        let entry = meeting(1, 3, 9);
        assert!(entry.is_movable() && entry.is_removable());
        let fixed = entry.clone().movable(false);
        assert!(!fixed.is_movable() && fixed.is_removable());
        let kept = entry.clone().removable(false);
        assert!(kept.is_movable() && !kept.is_removable());
        let locked = entry.clone().locked(true);
        assert!(!locked.is_movable() && !locked.is_removable());
        assert_ne!(fixed, entry);
        assert_ne!(kept, entry);
        assert_eq!(fixed.movable(true), entry);
    }

    #[test]
    fn a_colour_of_its_own_paints_the_entry_instead_of_its_tone() {
        let teal = Color::from_rgb8(0x0f, 0x76, 0x6e);
        let entry = meeting(1, 3, 9).tone(Tone::Success);
        assert_eq!(entry.colour_of(), None);
        assert_eq!(entry.paint_of(), Paint::Tone(Tone::Success));

        let coloured = entry.clone().colour(teal);
        assert_eq!(coloured.colour_of(), Some(teal));
        assert_eq!(coloured.paint_of(), Paint::Colour(teal));
        assert_eq!(coloured.tone_of(), Tone::Success);
        assert_ne!(coloured, entry);
        assert_eq!(coloured.clone(), coloured);
        assert_eq!(coloured.colour(None), entry);

        assert_eq!(Paint::default(), Paint::Tone(Tone::Primary));
        assert_eq!(Paint::from(Tone::Warning), Paint::Tone(Tone::Warning));
        assert_eq!(Paint::from(teal), Paint::Colour(teal));
    }

    #[test]
    fn occurrences_overlap_the_range_and_come_in_order() {
        let entries = Entries::utc().with([
            meeting(1, 5, 9),
            meeting(2, 3, 14),
            meeting(3, 3, 9),
            Entry::all_day(EntryId(4), "Trip", date(2026, 11, 2), date(2026, 11, 3)),
        ]);
        let found = entries.on(date(2026, 11, 3));
        let ids: Vec<_> = found.iter().map(|occurrence| occurrence.entry.0).collect();
        assert_eq!(ids, vec![4, 3, 2]);
        assert!(found[0].all_day);
        assert!(!found[1].all_day);

        let week = entries.between(date(2026, 11, 2), date(2026, 11, 8));
        assert_eq!(week.len(), 4);
        assert!(entries.on(date(2026, 11, 4)).is_empty());
    }

    #[test]
    fn an_entry_ending_at_midnight_does_not_touch_the_next_day() {
        let entries = Entries::utc().with([Entry::new(EntryId(1), "Late", at(3, 22), at(4, 0))]);
        assert_eq!(entries.on(date(2026, 11, 3)).len(), 1);
        assert!(entries.on(date(2026, 11, 4)).is_empty());
        let occurrence = entries.on(date(2026, 11, 3))[0];
        assert_eq!(
            occurrence.dates(&TimeZone::UTC),
            (date(2026, 11, 3), date(2026, 11, 3))
        );
        assert_eq!(occurrence.duration(), SignedDuration::from_hours(2));
    }

    #[test]
    fn an_entry_with_no_length_sits_on_its_day() {
        let entries =
            Entries::utc().with([Entry::new(EntryId(1), "Deadline", at(3, 17), at(3, 17))]);
        let found = entries.on(date(2026, 11, 3));
        assert_eq!(found.len(), 1);
        assert_eq!(
            found[0].dates(&TimeZone::UTC),
            (date(2026, 11, 3), date(2026, 11, 3))
        );
    }
}
