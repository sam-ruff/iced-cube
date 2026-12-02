//! Repeating spans: how often, and expanding them into occurrences.

use jiff::civil::Date;
use jiff::tz::TimeZone;
use jiff::{SignedDuration, Span, Timestamp};

use super::when::{When, midnight, next_day};

/// The most occurrences one span gives for a single range, so a rule that
/// never ends cannot run away with a very long range.
pub const MAX_OCCURRENCES: usize = 5_000;

/// The unit a span repeats in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Frequency {
    Daily,
    Weekly,
    Monthly,
    Yearly,
}

impl Frequency {
    pub const ALL: [Frequency; 4] = [
        Frequency::Daily,
        Frequency::Weekly,
        Frequency::Monthly,
        Frequency::Yearly,
    ];

    /// The span of `count` units.
    fn span(self, count: i64) -> Option<Span> {
        let span = Span::new();
        match self {
            Frequency::Daily => span.try_days(count),
            Frequency::Weekly => span.try_weeks(count),
            Frequency::Monthly => span.try_months(count),
            Frequency::Yearly => span.try_years(count),
        }
        .ok()
    }

    /// The longest one unit can be, in seconds. A day is 25 hours when the
    /// clocks go back.
    fn longest(self) -> i64 {
        const DAY: i64 = 25 * 60 * 60;
        match self {
            Frequency::Daily => DAY,
            Frequency::Weekly => 7 * DAY,
            Frequency::Monthly => 31 * DAY,
            Frequency::Yearly => 366 * DAY,
        }
    }
}

/// When a repeating span stops.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Ends {
    #[default]
    Never,
    /// After this many occurrences, counting the first.
    After(u32),
    /// No occurrence starts after this date.
    On(Date),
}

/// Which day of the month a monthly span falls on. The day, week and
/// weekday all come from the span's first date, so moving the span moves
/// the whole series with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum MonthlyOn {
    /// The same day of the month, such as the 2nd. A month too short for
    /// it uses its last day.
    #[default]
    Day,
    /// The same weekday in the same week of the month, such as the first
    /// Wednesday. A first date that is the fifth of its weekday in the
    /// month repeats on the last instead, as most months have no fifth.
    Weekday,
    /// The last of the first date's weekday in each month, such as the
    /// last Friday.
    LastWeekday,
}

impl MonthlyOn {
    pub const ALL: [MonthlyOn; 3] = [MonthlyOn::Day, MonthlyOn::Weekday, MonthlyOn::LastWeekday];

    /// The ways a monthly span starting on `date` can repeat, the one
    /// [`MonthlyOn::default_for`] picks first. [`MonthlyOn::Weekday`] is
    /// offered up to the fourth of a weekday in the month,
    /// [`MonthlyOn::LastWeekday`] when `date` is in the last seven days of
    /// its month, and [`MonthlyOn::Day`] always.
    pub fn offered(date: Date) -> Vec<MonthlyOn> {
        let mut offered = Vec::with_capacity(3);
        if week_of_month(date) <= 4 {
            offered.push(MonthlyOn::Weekday);
        }
        if is_in_last_week(date) {
            offered.push(MonthlyOn::LastWeekday);
        }
        offered.push(MonthlyOn::Day);
        offered
    }

    /// The way a new monthly span starting on `date` repeats: on the same
    /// weekday of the same week, or on the last such weekday when `date`
    /// is the fifth.
    pub fn default_for(date: Date) -> MonthlyOn {
        if week_of_month(date) <= 4 {
            MonthlyOn::Weekday
        } else {
            MonthlyOn::LastWeekday
        }
    }

    /// Whether a monthly span starting on `date` can repeat this way.
    pub fn fits(self, date: Date) -> bool {
        Self::offered(date).contains(&self)
    }

    /// The day a monthly span starting on `date` falls on, said this way:
    /// "the first Wednesday", "the last Wednesday" or "day 2".
    pub fn label(self, date: Date) -> String {
        let weekday = weekday_name(date.weekday());
        match self {
            MonthlyOn::Day => format!("day {}", date.day()),
            MonthlyOn::Weekday if week_of_month(date) <= 4 => {
                format!("the {} {weekday}", ordinal(week_of_month(date)))
            }
            MonthlyOn::Weekday | MonthlyOn::LastWeekday => format!("the last {weekday}"),
        }
    }

    /// The date of the occurrence in the month that starts on `month`,
    /// for a span first on `start`. `None` for [`MonthlyOn::Day`], which
    /// adds whole months instead.
    fn date_in(self, start: Date, month: Date) -> Option<Date> {
        let weekday = start.weekday();
        let nth = match self {
            MonthlyOn::Day => return None,
            MonthlyOn::Weekday if week_of_month(start) <= 4 => week_of_month(start),
            MonthlyOn::Weekday | MonthlyOn::LastWeekday => -1,
        };
        month.nth_weekday_of_month(nth, weekday).ok()
    }
}

/// The English name of a weekday, such as "Wednesday".
pub fn weekday_name(weekday: jiff::civil::Weekday) -> &'static str {
    use jiff::civil::Weekday;
    match weekday {
        Weekday::Monday => "Monday",
        Weekday::Tuesday => "Tuesday",
        Weekday::Wednesday => "Wednesday",
        Weekday::Thursday => "Thursday",
        Weekday::Friday => "Friday",
        Weekday::Saturday => "Saturday",
        Weekday::Sunday => "Sunday",
    }
}

/// "first" to "fourth" for 1 to 4, and "last" otherwise.
fn ordinal(nth: i8) -> &'static str {
    match nth {
        1 => "first",
        2 => "second",
        3 => "third",
        4 => "fourth",
        _ => "last",
    }
}

/// Which of its weekday in the month `date` is, from 1 to 5.
pub fn week_of_month(date: Date) -> i8 {
    (date.day() - 1) / 7 + 1
}

/// Whether `date` is in the last seven days of its month, so it is the
/// last of its weekday there.
pub fn is_in_last_week(date: Date) -> bool {
    date.days_in_month() - date.day() < 7
}

/// How a span repeats.
///
/// Occurrences are counted from the first, so a span on the 31st that
/// repeats monthly lands on the last day of shorter months and returns to
/// the 31st afterwards. A timed span keeps its local time across clock
/// changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Repeat {
    frequency: Frequency,
    interval: u32,
    ends: Ends,
    on: MonthlyOn,
}

impl Repeat {
    pub fn new(frequency: Frequency) -> Self {
        Self {
            frequency,
            interval: 1,
            ends: Ends::Never,
            on: MonthlyOn::Day,
        }
    }

    pub fn daily() -> Self {
        Self::new(Frequency::Daily)
    }

    pub fn weekly() -> Self {
        Self::new(Frequency::Weekly)
    }

    pub fn monthly() -> Self {
        Self::new(Frequency::Monthly)
    }

    pub fn yearly() -> Self {
        Self::new(Frequency::Yearly)
    }

    /// Repeats every `interval` units, such as every 2 weeks. At least 1.
    pub fn interval(mut self, interval: u32) -> Self {
        self.interval = interval.max(1);
        self
    }

    /// Stops after `count` occurrences, counting the first.
    pub fn count(mut self, count: u32) -> Self {
        self.ends = Ends::After(count);
        self
    }

    /// Stops once an occurrence would start after `date`.
    pub fn until(mut self, date: Date) -> Self {
        self.ends = Ends::On(date);
        self
    }

    pub fn frequency(&self) -> Frequency {
        self.frequency
    }

    pub fn every(&self) -> u32 {
        self.interval
    }

    pub fn ends(&self) -> Ends {
        self.ends
    }

    /// Sets which day of the month a monthly span falls on. Other
    /// frequencies keep it but do not use it.
    pub fn on(mut self, on: MonthlyOn) -> Self {
        self.on = on;
        self
    }

    pub fn monthly_on(&self) -> MonthlyOn {
        self.on
    }

    /// Whether the span falls on a weekday of the month rather than a day.
    fn by_weekday(&self) -> bool {
        self.frequency == Frequency::Monthly && self.on != MonthlyOn::Day
    }

    /// The span from the first occurrence, on `start`, to occurrence `index`.
    /// The first stays on `start` even where a weekday rule would put it
    /// elsewhere in the month, as every rule's first occurrence does.
    fn offset(&self, start: Date, index: u32) -> Option<Span> {
        let units = i64::from(index) * i64::from(self.interval);
        if !self.by_weekday() {
            return self.frequency.span(units);
        }
        if index == 0 {
            return Some(Span::new());
        }
        let month = start
            .first_of_month()
            .checked_add(Span::new().try_months(units).ok()?)
            .ok()?;
        let date = self.on.date_in(start, month)?;
        Span::new()
            .try_days(start.until(date).ok()?.get_days())
            .ok()
    }

    /// The longest one repetition can take, in seconds. A month on a
    /// weekday can be up to a week further on than a month on a day.
    fn longest(&self) -> i64 {
        const WEEK: i64 = 7 * 25 * 60 * 60;
        let longest = self
            .frequency
            .longest()
            .saturating_mul(i64::from(self.interval));
        if self.by_weekday() {
            longest.saturating_add(WEEK)
        } else {
            longest
        }
    }
}

/// One time a span happens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Instance {
    /// Which repetition this is, counted from 0.
    pub index: u32,
    pub start: Timestamp,
    /// The instant the occurrence stops at, which is not part of it.
    pub end: Timestamp,
    pub all_day: bool,
}

/// Occurrence `index` of `when` repeating by `repeat`, or `None` once it
/// has stopped repeating or the date is out of range. A span that does
/// not repeat has only occurrence 0.
pub fn nth(
    when: When,
    repeat: Option<Repeat>,
    time_zone: &TimeZone,
    index: u32,
) -> Option<Instance> {
    let Some(repeat) = repeat else {
        return (index == 0).then(|| first(when, time_zone));
    };
    if let Ends::After(count) = repeat.ends()
        && index >= count
    {
        return None;
    }
    let (start_date, start, end) = match when {
        When::Timed { start, end } => {
            let zoned = start.to_zoned_datetime(time_zone.clone());
            let offset = repeat.offset(zoned.date(), index)?;
            let moved = zoned.checked_add(offset).ok()?;
            let length = end.duration_since(start);
            let end = moved.timestamp().checked_add(length).ok()?;
            (moved.date(), moved.timestamp(), end)
        }
        When::AllDay { first, last } => {
            let moved = first.checked_add(repeat.offset(first, index)?).ok()?;
            let length = last.duration_since(first);
            let moved_last = moved.checked_add(length).ok()?;
            (
                moved,
                midnight(moved, time_zone),
                midnight(next_day(moved_last), time_zone),
            )
        }
    };
    if let Ends::On(date) = repeat.ends()
        && start_date > date
    {
        return None;
    }
    Some(Instance {
        index,
        start,
        end,
        all_day: when.is_all_day(),
    })
}

fn first(when: When, time_zone: &TimeZone) -> Instance {
    Instance {
        index: 0,
        start: when.start(time_zone),
        end: when.end(time_zone),
        all_day: when.is_all_day(),
    }
}

/// Whether `instance` overlaps the time from `from` up to `to`. One with no
/// length counts when it starts inside the range.
fn overlaps(instance: &Instance, from: Timestamp, to: Timestamp) -> bool {
    if instance.end <= instance.start {
        return instance.start >= from && instance.start < to;
    }
    instance.start < to && instance.end > from
}

/// The occurrences of `when` repeating by `repeat` that overlap the time
/// from `from` up to `to`, earliest first. At most [`MAX_OCCURRENCES`] are
/// returned.
pub fn occurrences(
    when: When,
    repeat: Option<Repeat>,
    time_zone: &TimeZone,
    from: Timestamp,
    to: Timestamp,
) -> Vec<Instance> {
    let Some(rule) = repeat else {
        let only = first(when, time_zone);
        return if overlaps(&only, from, to) {
            vec![only]
        } else {
            Vec::new()
        };
    };

    let mut found = Vec::new();
    let mut index = first_candidate(when, rule, time_zone, from);
    for _ in 0..2 * MAX_OCCURRENCES {
        if found.len() == MAX_OCCURRENCES {
            break;
        }
        let Some(instance) = nth(when, repeat, time_zone, index) else {
            break;
        };
        if instance.start >= to {
            break;
        }
        if overlaps(&instance, from, to) {
            found.push(instance);
        }
        let Some(next) = index.checked_add(1) else {
            break;
        };
        index = next;
    }
    found
}

/// How many times [`first_candidate`] jumps ahead at most.
const JUMPS: usize = 48;

/// An index no later than the first occurrence that can reach `from`,
/// found by jumping ahead by the longest each repetition can be.
fn first_candidate(when: When, repeat: Repeat, time_zone: &TimeZone, from: Timestamp) -> u32 {
    let at = |index| nth(when, Some(repeat), time_zone, index);
    let mut index: u32 = 0;
    // Each jump lands short of `from`, and a handful get close enough.
    for _ in 0..JUMPS {
        let Some(instance) = at(index) else {
            break;
        };
        let short_by = from.duration_since(instance.end);
        if short_by <= SignedDuration::ZERO {
            break;
        }
        let jump = short_by.as_secs() / repeat.longest().max(1);
        let mut jump = u32::try_from(jump).unwrap_or(u32::MAX - index);
        // A jump past the end of the series is halved until it lands on it.
        while jump > 0 && index.checked_add(jump).and_then(at).is_none() {
            jump /= 2;
        }
        if jump == 0 {
            break;
        }
        index = index.saturating_add(jump);
    }
    index
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::calendar::rules::instant;
    use jiff::civil::{date, time};

    fn utc(year: i16, month: i8, day: i8, hour: i8) -> Timestamp {
        instant(date(year, month, day), time(hour, 0, 0, 0), &TimeZone::UTC)
    }

    fn hour_from(start: Timestamp) -> When {
        let end = start
            .checked_add(SignedDuration::from_hours(1))
            .unwrap_or(start);
        When::timed(start, end)
    }

    #[test]
    fn a_span_that_does_not_repeat_has_one_occurrence() {
        let when = hour_from(utc(2026, 6, 1, 9));
        assert_eq!(
            nth(when, None, &TimeZone::UTC, 0).map(|i| i.start),
            Some(utc(2026, 6, 1, 9))
        );
        assert_eq!(nth(when, None, &TimeZone::UTC, 1), None);
        let all = occurrences(
            when,
            None,
            &TimeZone::UTC,
            utc(2026, 1, 1, 0),
            utc(2027, 1, 1, 0),
        );
        assert_eq!(all.len(), 1);
    }

    #[test]
    fn whole_days_keep_their_length_and_count_stops_the_series() {
        let when = When::all_day(date(2026, 6, 1), date(2026, 6, 2));
        let rule = Repeat::weekly().count(2);
        let all = occurrences(
            when,
            Some(rule),
            &TimeZone::UTC,
            utc(2026, 1, 1, 0),
            utc(2027, 1, 1, 0),
        );
        assert_eq!(all.len(), 2);
        assert!(all.iter().all(|instance| instance.all_day));
        assert_eq!(all[1].start, utc(2026, 6, 8, 0));
        assert_eq!(all[1].end, utc(2026, 6, 10, 0));
    }

    fn days_of(when: When, rule: Repeat, from: Timestamp, to: Timestamp) -> Vec<Date> {
        occurrences(when, Some(rule), &TimeZone::UTC, from, to)
            .iter()
            .map(|instance| instance.start.to_zoned_datetime(TimeZone::UTC).date())
            .collect()
    }

    #[test]
    fn a_monthly_span_on_its_weekday_lands_on_the_same_week_each_month() {
        // Wednesday 2 December 2026 is the first Wednesday.
        let when = hour_from(utc(2026, 12, 2, 9));
        let rule = Repeat::monthly().on(MonthlyOn::Weekday);
        let days = days_of(when, rule, utc(2026, 12, 1, 0), utc(2027, 7, 1, 0));
        assert_eq!(
            days,
            [
                date(2026, 12, 2),
                date(2027, 1, 6),
                date(2027, 2, 3),
                date(2027, 3, 3),
                date(2027, 4, 7),
                date(2027, 5, 5),
                date(2027, 6, 2),
            ]
        );
    }

    #[test]
    fn the_fourth_and_the_last_differ_in_a_month_with_five() {
        // Wednesday 24 February 2027 is both the fourth and the last.
        let when = hour_from(utc(2027, 2, 24, 9));
        let window = (utc(2027, 3, 1, 0), utc(2027, 4, 1, 0));
        // March 2027 has five Wednesdays: the 3rd, 10th, 17th, 24th and 31st.
        let fourth = days_of(
            when,
            Repeat::monthly().on(MonthlyOn::Weekday),
            window.0,
            window.1,
        );
        let last = days_of(
            when,
            Repeat::monthly().on(MonthlyOn::LastWeekday),
            window.0,
            window.1,
        );
        assert_eq!(fourth, [date(2027, 3, 24)]);
        assert_eq!(last, [date(2027, 3, 31)]);
    }

    #[test]
    fn the_last_friday_follows_february_in_leap_and_other_years() {
        let when = When::all_day(date(2027, 1, 29), date(2027, 1, 29));
        let rule = Repeat::monthly().on(MonthlyOn::LastWeekday);
        let days = days_of(when, rule, utc(2027, 2, 1, 0), utc(2027, 3, 1, 0));
        assert_eq!(days, [date(2027, 2, 26)]);
        let leap = When::all_day(date(2028, 1, 28), date(2028, 1, 28));
        let days = days_of(leap, rule, utc(2028, 2, 1, 0), utc(2028, 3, 1, 0));
        assert_eq!(days, [date(2028, 2, 25)]);
    }

    #[test]
    fn the_first_occurrence_stays_on_the_start_even_off_the_rule() {
        // Wednesday 2 December 2026 is not in the last week of its month.
        let when = hour_from(utc(2026, 12, 2, 9));
        let rule = Repeat::monthly().on(MonthlyOn::LastWeekday);
        let days = days_of(when, rule, utc(2026, 12, 1, 0), utc(2027, 2, 1, 0));
        assert_eq!(days, [date(2026, 12, 2), date(2027, 1, 27)]);
    }

    #[test]
    fn a_fifth_weekday_repeats_on_the_last() {
        // Wednesday 30 December 2026 is the fifth Wednesday.
        let when = hour_from(utc(2026, 12, 30, 9));
        let rule = Repeat::monthly().on(MonthlyOn::Weekday);
        let days = days_of(when, rule, utc(2027, 1, 1, 0), utc(2027, 3, 1, 0));
        assert_eq!(days, [date(2027, 1, 27), date(2027, 2, 24)]);
    }

    #[test]
    fn every_other_month_on_a_weekday_honours_count_and_until() {
        let when = hour_from(utc(2026, 12, 2, 9));
        let rule = Repeat::monthly()
            .on(MonthlyOn::Weekday)
            .interval(2)
            .count(3);
        let days = days_of(when, rule, utc(2026, 1, 1, 0), utc(2028, 1, 1, 0));
        assert_eq!(
            days,
            [date(2026, 12, 2), date(2027, 2, 3), date(2027, 4, 7)]
        );
        let until = Repeat::monthly()
            .on(MonthlyOn::Weekday)
            .until(date(2027, 2, 2));
        let days = days_of(when, until, utc(2026, 1, 1, 0), utc(2028, 1, 1, 0));
        assert_eq!(days, [date(2026, 12, 2), date(2027, 1, 6)]);
    }

    #[test]
    fn a_weekday_series_that_began_long_ago_is_found_in_a_late_window() {
        // Wednesday 3 January 2001 was the first Wednesday.
        let when = hour_from(utc(2001, 1, 3, 9));
        let rule = Repeat::monthly().on(MonthlyOn::Weekday);
        let days = days_of(when, rule, utc(2026, 12, 1, 0), utc(2027, 1, 1, 0));
        assert_eq!(days, [date(2026, 12, 2)]);
    }

    #[test]
    fn the_day_mode_is_the_default_and_other_frequencies_ignore_the_mode() {
        assert_eq!(Repeat::monthly().monthly_on(), MonthlyOn::Day);
        let when = hour_from(utc(2026, 12, 2, 9));
        let plain = days_of(
            when,
            Repeat::weekly(),
            utc(2026, 12, 1, 0),
            utc(2027, 1, 1, 0),
        );
        let marked = days_of(
            when,
            Repeat::weekly().on(MonthlyOn::LastWeekday),
            utc(2026, 12, 1, 0),
            utc(2027, 1, 1, 0),
        );
        assert_eq!(plain, marked);
        let by_day = days_of(
            when,
            Repeat::monthly(),
            utc(2027, 1, 1, 0),
            utc(2027, 2, 1, 0),
        );
        assert_eq!(by_day, [date(2027, 1, 2)]);
    }

    #[test]
    fn the_modes_offered_and_the_default_follow_the_date() {
        let cases = [
            (
                date(2026, 12, 1),
                vec![MonthlyOn::Weekday, MonthlyOn::Day],
                MonthlyOn::Weekday,
            ),
            (
                date(2026, 12, 22),
                vec![MonthlyOn::Weekday, MonthlyOn::Day],
                MonthlyOn::Weekday,
            ),
            (
                date(2026, 12, 28),
                vec![MonthlyOn::Weekday, MonthlyOn::LastWeekday, MonthlyOn::Day],
                MonthlyOn::Weekday,
            ),
            (
                date(2026, 12, 29),
                vec![MonthlyOn::LastWeekday, MonthlyOn::Day],
                MonthlyOn::LastWeekday,
            ),
            (
                date(2026, 12, 31),
                vec![MonthlyOn::LastWeekday, MonthlyOn::Day],
                MonthlyOn::LastWeekday,
            ),
            // February 2027 has 28 days, so the 22nd starts its last week.
            (
                date(2027, 2, 22),
                vec![MonthlyOn::Weekday, MonthlyOn::LastWeekday, MonthlyOn::Day],
                MonthlyOn::Weekday,
            ),
            (
                date(2028, 2, 22),
                vec![MonthlyOn::Weekday, MonthlyOn::Day],
                MonthlyOn::Weekday,
            ),
            (
                date(2028, 2, 29),
                vec![MonthlyOn::LastWeekday, MonthlyOn::Day],
                MonthlyOn::LastWeekday,
            ),
        ];
        for (day, offered, default) in cases {
            assert_eq!(MonthlyOn::offered(day), offered, "{day}");
            assert_eq!(MonthlyOn::default_for(day), default, "{day}");
            assert!(MonthlyOn::default_for(day).fits(day), "{day}");
        }
        assert!(!MonthlyOn::LastWeekday.fits(date(2026, 12, 2)));
    }

    #[test]
    fn each_mode_is_said_from_the_date() {
        let second = date(2026, 12, 9);
        assert_eq!(MonthlyOn::Weekday.label(second), "the second Wednesday");
        assert_eq!(MonthlyOn::Day.label(second), "day 9");
        assert_eq!(
            MonthlyOn::Weekday.label(date(2026, 12, 2)),
            "the first Wednesday"
        );
        assert_eq!(
            MonthlyOn::Weekday.label(date(2026, 12, 17)),
            "the third Thursday"
        );
        assert_eq!(
            MonthlyOn::Weekday.label(date(2027, 2, 24)),
            "the fourth Wednesday"
        );
        assert_eq!(
            MonthlyOn::LastWeekday.label(date(2027, 2, 24)),
            "the last Wednesday"
        );
        assert_eq!(
            MonthlyOn::Weekday.label(date(2026, 12, 30)),
            "the last Wednesday"
        );
    }

    #[test]
    fn the_first_candidate_never_skips_an_occurrence() {
        for repeat in [
            Repeat::daily(),
            Repeat::weekly().interval(3),
            Repeat::monthly(),
            Repeat::monthly().on(MonthlyOn::Weekday),
            Repeat::monthly().on(MonthlyOn::LastWeekday).interval(2),
            Repeat::yearly(),
        ] {
            let when = hour_from(utc(2001, 1, 31, 9));
            let from = utc(2026, 6, 15, 0);
            let index = first_candidate(when, repeat, &TimeZone::UTC, from);
            if index == 0 {
                continue;
            }
            let Some(previous) = nth(when, Some(repeat), &TimeZone::UTC, index - 1) else {
                panic!("{repeat:?}");
            };
            assert!(previous.end <= from, "{repeat:?}");
        }
    }
}
