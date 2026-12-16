---
title: Calendar
description: Entries in day, week, month, year, schedule and four-day views, with triggers for when they are created, due or about to be.
group: Data
order: 6
module: data::calendar
imports: |
  use iced_cube::calendar;
  use iced_cube::data::calendar::{Entries, Entry, EntryId, MonthlyOn, Output, Repeat, State, Tone, View};
  use iced_cube::data::calendar::schedule::{Anchor, Scheduler, Trigger};
keywords: [events, schedule, scheduler, reminders, alarm, agenda, month, week, date, appointment]
related: [toast, data-table, dialog, scroll-area]
hero: calendar/month
stories: [calendar/month, calendar/week, calendar/agenda, calendar/year, calendar/create, calendar/confirm, calendar/status, calendar/colours, calendar/form, calendar/viewing, calendar/read-only, calendar/repeating, calendar/skipping, calendar/themed, calendar/keyboard, calendar/reminders, calendar/missed, calendar/triggers]
api:
  - name: "State::new(today) / State::at(now, entries)"
    description: "A calendar showing the month of today. The calendar never reads the clock, so today's date, or the current time for the now line, is passed in."
  - name: ".with_entries(entries) / .with_view(View) / .with_week_start(weekday) / .with_cursor(date) / .with_selection(selection)"
    description: "Sets the entries, the starting view (Day, Week, Month, Year, Agenda or FourDays), the day weeks start on (Monday by default), the period on show and what is selected."
  - name: ".read_only() / .with_allow(Allow) / state.set_allow(Allow)"
    description: "Limits what the user may do through the calendar itself: Allow has create, reschedule and remove, and Allow::NONE is read-only. Insert and Remove events from the app always apply."
  - name: "Entries::utc() / Entries::system() / Entries::new(time_zone)"
    description: "An empty collection shown in UTC, the system's time zone or one you name. Add to it with .with([...]) or .insert(entry)."
  - name: "Entry::new(id, title, start, end) / Entry::all_day(id, title, first, last)"
    description: "A timed entry between two instants, or one covering whole days. Chain .tone(Tone), .tag(\"work\"), .repeat(Repeat), .location(\"Room 4\") and .notes(text), and read them back with location_of() and notes_of()."
  - name: ".icon(glyph) / .icon_label(text) / .emphasis(Emphasis) / .locked(bool)"
    description: "Marks an entry's status in every view: a small muted icon before its time or title, never cut off, with a tooltip; Solid, Outlined, Struck, Faded or Hatched; and a lock that stops the calendar's own drags and Delete key."
  - name: ".movable(bool) / .removable(bool) / is_movable() / is_removable() / state.can_move(&entry) / state.can_remove(&entry)"
    description: "Lets an entry be moved but not removed, or removed but not moved. Both are on by default, and locked turns both off. movable covers every drag, resize and Event::Reschedule or MoveDays; removable covers the Delete key and Event::Delete. The state's can_move and can_remove also take Allow into account."
  - name: ".colour(Color) / colour_of() / paint_of()"
    description: "Draws an entry in a colour of the app's own, such as its calendar's, instead of its Tone, in every view and theme. Its washes, outline, stripes and selected fill come from that colour the same way as from a tone. A colour too close to the page is moved until its marks show, and text on it towards whatever reads. paint_of() gives the Paint it is drawn in."
  - name: ".with_proposals(bool) / Output::Proposed / Event::Confirm / Event::Discard / state.pending()"
    description: "Makes drags and the Delete key ask first: the change comes back as Output::Proposed with before and after, is drawn where it would go, and applies only on Confirm (or Event::Insert of the proposed entry). Off by default."
  - name: ".with_activate_on_second_press(bool) / .with_double_click(duration) / Event::DoublePress(Selection)"
    description: "A double click or double tap selects and activates. A second press on the selection also activates unless turned off, which suits touch screens and is the default."
  - name: "Event::MoveDays { entry, start, days } / Event::Delete(id)"
    description: "Sent by a drag by whole days in the month or the strip of whole-day entries, and by the Delete key. Both follow Allow and locked entries."
  - name: "calendar::entry_id(id, start) / calendar::day_id(date) / hours_id() / point_at(bounds, days, day, minute, first_hour, hour_height)"
    description: "Ids on every chip, bar, block, schedule row and day, and the point of a time in the hours, for finding exactly one thing in tests and driving drags."
  - name: "calendar::today_button_id() / previous_button_id() / next_button_id() / view_menu_id()"
    description: "Ids on the header's controls."
  - name: "instant(date, time, &time_zone)"
    description: "The instant it is a time on a date in a time zone, for building entries without handling errors."
  - name: "Repeat::daily() / weekly() / monthly() / yearly()"
    description: "How an entry repeats. Chain .interval(n) for every n units, and .count(n) or .until(date) to stop."
  - name: "Repeat::monthly().on(MonthlyOn)"
    description: "Which day of the month a monthly entry falls on: MonthlyOn::Day (the default, such as the 2nd), MonthlyOn::Weekday (such as the first Wednesday) or MonthlyOn::LastWeekday (such as the last Friday). The day, week and weekday come from the entry's first date."
  - name: "MonthlyOn::offered(date) / MonthlyOn::default_for(date) / on.fits(date) / on.label(date)"
    description: "The ways a monthly entry starting on a date can fall, the one a new monthly repeat takes, whether one fits, and how to say it (\"the first Wednesday\", \"the last Wednesday\", \"day 2\")."
  - name: ".skip(index) / .skipping(indices) / skipped_of() / skips(index)"
    description: "Leaves out occurrences of a repeating entry, counted from the first as 0. A skipped occurrence is not drawn and sets off no trigger, and still counts towards .count(n)."
  - name: "state.selected_occurrence() / repeat::occurrence_at(&entry, &time_zone, start)"
    description: "The occurrence that is selected, or the one starting at an instant, with the index that .skip takes. None when no entry is selected, when nothing starts then, or when the entry skips that occurrence."
  - name: "state.update(Event)"
    description: "Applies an event and returns an Output: Selected, Opened, Requested, Changed or Viewed."
  - name: "Event::Press(Selection)"
    description: "A press on a day, a time slot or an entry. The first press selects it and a press on what is already selected activates it."
  - name: "Event::Insert(entry) / Event::Remove(id) / Event::Reschedule { .. }"
    description: "Adds or replaces, removes or moves an entry, and returns Output::Changed with what changed."
  - name: "Event::Show(View) / Next / Previous / Today / GoTo(date) / OpenDay(date)"
    description: "Switches view or moves the period on show. Returns Output::Viewed with the new range when it changes."
  - name: "Event::Tick(now)"
    description: "Sets the current time, which moves today and the now line."
  - name: "Output::Requested(draft)"
    description: "The user asked for a new entry, by pressing a day or time twice or dragging across empty space. Nothing is added until you send Event::Insert."
  - name: "Output::Opened { entry, start }"
    description: "The user pressed a selected entry again. Show or edit it."
  - name: "state.entries() / state.selection() / state.selected_entry() / state.range() / state.title()"
    description: "The entries, what is selected, the first and last date on show and the period in words."
  - name: "entries.occurrences(from, to) / entries.between(first, last) / entries.on(date)"
    description: "Every occurrence in a range, with repeating entries expanded."
  - name: "calendar(&state)"
    description: "Renders the calendar. Until .on_event is set it is read-only: entries keep their colours, and nothing can be pressed or dragged."
  - name: ".on_event(f)"
    description: "Maps calendar events to your message, such as Message::Calendar."
  - name: ".hours(8..18) / .hour_height(pixels)"
    description: "The hours the week and day views show, and the least height of each. Fewer hours stretch to fill the space; the whole day scrolls."
  - name: ".header(bool) / .width(length) / .height(length)"
    description: "Hides the Today button, the arrows, the title and the menu of views, or sets the size. The calendar fills the space it is given."
  - name: ".header_leading(element) / .header_trailing(element)"
    description: "Something of the app's at the start of the header, before Today, or at its end, after the menu of views."
  - name: ".start_at_hour(hour)"
    description: "Scrolls a whole-day week or day view to an hour whenever a timed view comes on show and when Today is pressed."
  - name: "calendar::scroll_to_hour(hour, hour_height) / calendar::scroll_id()"
    description: "A task that scrolls the week or day view so an hour is at the top, such as 8 when the calendar opens, and the id of the scrollable for anything else."
  - name: "editor::State::new(&draft, &time_zone) / editor::State::edit(&entry, &time_zone)"
    description: "The state of the entry form, started from the span the calendar asked for or from an existing entry."
  - name: "editor(&form).on_event(f).on_submit(message)"
    description: "Renders the form: title, all day, start and end date and time, how often it repeats and when that stops, colour, location and notes. on_submit is sent on Enter in the title or the location. .shortcuts(Shortcuts) sets the editing shortcuts of its text fields."
  - name: "form.update(editor::Event) / form.entry(new_id) / form.when() / form.repeat()"
    description: "Applies a change, and gives the entry, span or repeat rule the form describes. A changed entry keeps its id; a blank title is saved as \"(No title)\"."
  - name: "editor(&form).read_only(true)"
    description: "Shows the entry as plain, legible text, a name and a value per row, for an entry the user may look at but not change. Nothing can be pressed or typed into and no events are sent. Rows that would say nothing are left out."
  - name: "editor::State::with_colour_label(name) / form.colour() / editor::Event::Colour(Option<Color>)"
    description: "Names an entry's own colour in the colour menu and the read-only form (\"Custom\" otherwise), reads it, or sets or clears it. Picking a tone with editor::Event::Tone drops it."
  - name: "editor::notes_id()"
    description: "The id of the notes field, for focusing it."
  - name: "editor(&form).without(Part) / editor(&form).fields()"
    description: "Leaves parts of the form out, or gives each part as its own element (title, all_day, starts, ends, repeat, every, on, stops, colour, location, notes) for the app to lay out."
  - name: "form.notes_content() / form.picker_month() / form.interval_text() / form.count_text() / form.week_start()"
    description: "What an app needs to draw the form itself: the notes buffer, the month the open date picker shows, and the number fields as typed."
  - name: "editor::month_grid(month, week_start, chosen, on_pick)"
    description: "The month of days the form's date picker draws, for a picker of the app's own."
  - name: "calendar::rules::occurrences(when, repeat, &time_zone, from, to)"
    description: "When, Repeat and occurrence expansion in a module that uses no iced types, so the same rules can expand spans outside the calendar's entries."
  - name: "Scheduler::new().with(trigger)"
    description: "Collects triggers. Chain .resume_from(watermark) to receive what was missed since a saved time, and .grace(duration) to change what counts as late."
  - name: "Trigger::new(key).at(anchor) / .before(anchor, lead) / .after(anchor, delay) / .on(change)"
    description: "A rule with your own key. Anchors are Start and End; changes are Created, Updated and Removed. Chain .every(period) to repeat before the anchor and .scope(Scope) to limit it to a tag or an entry."
  - name: "scheduler.poll(&entries, now)"
    description: "Returns every Fired that came due since the last poll, earliest first, each once. Late ones carry Delivery::Missed with how late they are."
  - name: "scheduler.observe(&changed)"
    description: "Returns the Fired for triggers on changes. Pass what Output::Changed holds."
  - name: "scheduler.snooze(&fired, until) / scheduler.watermark() / scheduler.next_due(&entries, after)"
    description: "Delivers a fired trigger again later, gives the time of the last poll to save, and finds the next time anything is due."
  - name: "schedule::timer(&scheduler, &entries) / schedule::clock()"
    description: "Subscriptions that tick every 30 seconds with the current time: the timer while the scheduler has a timed trigger and there are entries, the clock always."
  - name: "calendar::default_keymap()"
    description: "The default shortcuts as a Keymap<Action>. Bind, unbind or clear chords to change them."
  - name: "action.event(&state)"
    description: "Turns a resolved Action into the Event to pass to state.update, or None when it would do nothing."
---

The app owns a `calendar::State` and routes events into it. The state holds the entries, so adding, moving and removing them all go through `state.update`, and each change comes back as `Output::Changed`.

## Views

The header has a Today button, arrows for the previous and next period, the period in words and a menu of views:

- **Day**, **Week** and **4 days** put days side by side against the hours, with whole-day entries in a strip along the top and a line at the current time. Four days start on the day on show, where a week starts on Monday or the day you set.
- **Month** is a grid of weeks. Whole-day entries and ones that span days are bars; a timed entry within a day is a dot in its tone, its start time and its title. A day with more than fit shows a count that opens the day.
- **Year** shows twelve small months, with a dot under each day that has an entry. Select a day and switch view to see it.
- **Schedule** lists the month's entries, each day's date beside them. In code it is `View::Agenda`.

Switching view goes to the selected day, so pressing a day in the year or the month and choosing Day opens that day.

## Passing in the time

The calendar never reads the clock. Give it today's date with `State::new(today)`, or the current time with `State::at(now, entries)`, and keep it current by sending `Event::Tick(now)` from `schedule::clock()`. That keeps "today" right in an app left open overnight, and makes every test repeatable.

Timed entries are stored as instants and shown in the time zone of the `Entries` collection. Whole-day entries are dates, so a holiday is the same day wherever it is shown.

## Selecting, opening and creating

The first press on a day, a time or an entry selects it. A double click or a double tap activates it: an entry returns `Output::Opened`, and a day or a time returns `Output::Requested` with the span to create.

By default a press on what is already selected activates it too, however long after the first, which is what a touch screen wants. Where a double click should be the only way to open things, turn that off with `with_activate_on_second_press(false)`: a single click then only selects.

In the week and day views a mouse can also drag: across empty space to ask for an entry of that length, on an entry to move it, and on its top or lower edge to change when it starts or ends, keeping the other edge where it is. Drags snap to 15 minutes, and a resized entry is never shorter than that. An edge that is on another day or outside the hours on show cannot be dragged, and on a short entry the edges take less of it, so the middle is always left to move it by. In the month, and in the strip of whole-day entries above the hours, an entry is dragged by whole days: a timed one keeps its time of day and a whole-day one its length. A finger scrolls instead, so on a touch screen entries are created with two taps and edited in whatever the app opens.

`Requested` and `Opened` are where the app shows its dialog or side panel, as the "Creating and editing" example does.

## Asking before a change

Normally a drag or the Delete key changes the entries at once and reports `Output::Changed`. With `with_proposals(true)` it proposes instead: `Output::Proposed` carries the entry before and after, the entries stay as they were, and the calendar draws the entry faintly where it would go (or struck through, for a removal) while the app asks. `Event::Confirm` applies it and `Event::Discard` puts it back; sending `Event::Insert` with the proposed entry also confirms it. The "Confirm before changing" example asks with an alert dialog that a click outside cancels.

## Status at a glance

An entry can say how it stands without words in its title. `.emphasis(...)` draws it `Outlined` (tentative or unanswered), `Struck` (declined), `Faded` (cancelled) or `Hatched` (private or busy), and `.icon(glyph)` puts a small muted glyph before its time or title, which is never cut off, with `.icon_label(...)` as its tooltip. `.locked(true)` lets an entry be selected and opened while the calendar's own drags and Delete key leave it alone; the app can still change it. To keep only one of those, `.movable(false)` stops the drags and resizes but still lets the Delete key remove the entry, such as for an invitation whose time is the organiser's to change, and `.removable(false)` keeps the entry from being deleted while it can still be dragged. `state.can_move(&entry)` and `state.can_remove(&entry)` combine these with `Allow`, for an app that shows its own Delete or Move buttons.

## The entry form

`calendar::editor` is a ready-made form for that dialog: a title, an "All day" check box, a start and an end each with a date and a time, how the entry repeats, its colour (each with a swatch), where it is and notes. It has no buttons, so it fits a dialog, a popover or a side panel with whatever actions the app wants.

```rust
use iced_cube::data::calendar::editor::{self, editor};

// The calendar asked for a new entry, or the user opened one.
let form = editor::State::new(&draft, calendar.time_zone());
let form = editor::State::edit(entry, calendar.time_zone());

// In the dialog's body.
editor(&form).on_event(Message::Form).on_submit(Message::Save)

// On Save. A new entry takes the id given; a changed one keeps its own.
let entry = form.entry(calendar.entries().next_id());
calendar.update(calendar::Event::Insert(entry));
```

A date opens a small month to pick from. The time menus list the day in quarter hours and open with the chosen time in the middle. Typing filters them, and a time off the quarter hours, such as 9:40, can be typed and confirmed with Enter. Moving the start carries the end along, so the entry keeps its length, and an end earlier than the start on the same day is taken to mean the next day. Turning "All day" on hides the times and keeps the dates.

Choosing a repeat adds two rows. "Every" takes a number, so "Weekly" with 2 is every two weeks, and says the day it falls on, as "weeks on Wednesday" or "year on 2 December". "Monthly" adds a third row, "On", which offers the start's weekday in its week ("the first Wednesday"), the last of that weekday when the start is in the month's final seven days ("the last Wednesday"), and the day of the month ("day 2"). A new monthly repeat takes the weekday, or the last weekday for a fifth one, and moving the start to a date the choice no longer fits picks again. "Stops" is never, on a date picked from a month, or after a number of times, counting the first. The number fields keep only digits, and a blank one counts as 1. The last date stays on or after the start.

The location is a line of text, and the notes run over as many lines as are typed. Both are kept on the entry and read back with `location_of()` and `notes_of()`; the calendar itself does not draw them, so show them wherever suits the app. Enter in the title or the location sends `on_submit`, and in the notes it starts a new line.

The form is as tall as its fields and grows when a repeat is chosen. A [dialog](../dialog/) keeps its title and buttons in view and scrolls the form when the window is short. Tab reaches every field, menu, check box and button in it, and one Escape closes the dialog once any open list has closed.

To lay the form out differently, `.without(Part::Location)` leaves a part out, and `.fields()` gives every part as its own element, so an app can put them in headed columns among fields of its own, as the "Laying out the form" example does. An app can also draw the whole form itself from `editor::State` and send its `editor::Event`s: `notes_content()`, `picker_month()`, `interval_text()` and `count_text()` give what such a view needs, and `editor::month_grid` draws the month to pick from.

For an entry the user may open but not change, such as one from a calendar shared with them, `.read_only(true)` shows it as plain text in the theme's ordinary colours rather than as greyed-out controls, each row a name and a value lined up in one column: the title, when it happens ("Fri 19 Jun 2026, 11:00 to 12:30"), how it repeats ("Every 2 weeks, 6 times"), its colour, where it is and its notes. Rows that would say nothing, such as an end on the same day or a blank location, are left out. A form without `.on_event` still renders every control disabled, as before. The "Viewing an entry" example opens a read-only form in a dialog with only a Close button, over a calendar made with `State::read_only()`.

An entry with a colour of its own lists it first in the colour menu as "Custom", or by the name given with `editor::State::with_colour_label`, such as the name of its calendar. It stays in the menu after a tone is picked, so the choice can be undone.

Saving with `form.entry(..)` keeps what the form does not show from the entry it opened with: its tag, icon, emphasis, and whether it is locked, movable or removable. For an entry that cannot be moved, show the form read-only, or leave out its `Part::Starts` and `Part::Ends`, so its times are not offered for editing.

The form is optional. An app that wants different fields builds its own and sends `Event::Insert`.

## Read-only calendars and your own controls

`State::read_only()` makes a calendar people can look through but not change: days and entries can still be selected, entries opened, and the period and view switched, but a second press or a drag asks for nothing, entries cannot be dragged, and the Remove shortcut does nothing. For something in between, `with_allow(Allow { .. })` sets `create`, `reschedule` and `remove` one by one, and `set_allow` changes them later, such as when a shared calendar comes on show.

These limits are about the calendar's own gestures and shortcuts. `Event::Insert` and `Event::Remove` always apply, so anything in your app can change the entries: a form, a toolbar button, a context menu, a sync from a server. Build whatever controls suit the app and send those events; the "Read-only, with your own controls" example does this with a text field and two buttons. The same works on an editable calendar, where your controls sit beside the built-in gestures, and with `.header(false)` you can replace the header too, using `state.title()` and the navigation events.

A calendar with no `.on_event` at all is a picture: it shows the entries and responds to nothing.

## Repeating entries

A repeating entry is one entry with a rule. Occurrences are counted from the first, so an entry on the 31st that repeats monthly uses the last day of shorter months and returns to the 31st afterwards, and a timed entry keeps its local time when the clocks change. Dragging one occurrence moves the whole series by the same amount, and resizing one by either edge makes every occurrence that length. A monthly entry can instead fall on a weekday of the month, such as the first Wednesday or the last Friday, with `Repeat::monthly().on(MonthlyOn::Weekday)` or `MonthlyOn::LastWeekday`; the week and weekday come from its first date, so dragging the series moves them too. There is no way to move a single occurrence.

An occurrence can be left out with `.skip(index)`, counting the first as 0, and any number of them can be. A skipped occurrence is not drawn in any view and sets off no trigger, and it still counts towards a repeat that ends after a number of times, so four Fridays with one skipped are three. `state.selected_occurrence()` gives the occurrence the user selected with its `index`, which is how the "Skipping one occurrence" example skips the one that was pressed. When the selected occurrence is skipped, its day is selected in its place.

The numbers follow the rule's steps. They stay when the series is dragged, given an end, or moved to another day of the month. They are forgotten when the frequency or the interval changes or the entry stops repeating, whether through the entry form or `.repeat(...)`. `.skipping([])` brings every occurrence back.

The rules live in `calendar::rules`, which uses only `jiff` and works on a `When` and a `Repeat` rather than an entry, so other code in the app can list the same occurrences the window shows.

## Triggers

Triggers tell the app when an entry is created, due, almost due or over. They are built from a few base parts and carry a key of your own type. The [Calendar events](../../calendar-events/) guide works through them, from a single reminder to catching up on the ones missed while the app was closed.

## Theming

The calendar has no colours of its own. Surfaces, lines, text, today's pill, the selection ring and the now line come from the theme's tokens, so it follows the light and dark themes and any palette built with `theme::Config`, like every other component; see [Theming](../../theming/).

An entry's `Tone` names a token, not a colour: `Primary`, `Neutral` (the muted text colour), `Success`, `Warning` and `Destructive`. An entry is drawn as a wash of that colour over the background, and filled with it when selected. With the default palettes the primary is near black or near white, so `Primary` and `Neutral` look alike; give the theme a coloured primary, as the "Custom theme" example does, to tell them apart. For finer control, the functions in `calendar::style` return each part's colours from a `Tokens` value.

Where the colour is the app's data rather than the theme's, such as the colour a person gave each of their calendars, `.colour(color)` draws the entry in it instead of its tone, as the "Colours of your own" example does. Every view and emphasis derives its wash, outline, stripes and selected fill from that colour exactly as it would from a tone, so the entries still look at home in light and dark. The colour is always drawn opaque. A colour too close to the page to see, such as white on the light theme, is moved just far enough towards the foreground that its stripe, outline and dots stand out, while paler colours that can still be seen keep their hue, and text on it is moved towards black or white until it reads. The entry form lists such a colour as "Custom", or by a name the app gives it.

## Narrow screens

Below 480 pixels the month shows a dot for each entry and lists the selected day underneath, and the schedule puts each date above its entries. A week or four days too narrow for their columns show one day under a strip of the days to pick from. The year drops to as many months across as fit. The header keeps the title beside the menu of views and moves its buttons to a second line.

## Limits

- Day and month names are in English, and times use the 24-hour clock.
- One time zone per calendar.
- A calendar showing the whole day opens at midnight unless given `.start_at_hour(...)` or limited with `.hours(...)`.
- Removing an entry from the keyboard does not ask first unless `with_proposals(true)` is on.
- Moving one occurrence of a repeating entry moves the whole series.

## Testing an app's calendar

Every chip, bar, block and schedule row has the id `calendar::entry_id(entry, start)`, every day `calendar::day_id(date)`, and the header's buttons have ids of their own, so an `iced_test` simulator can press exactly one thing whatever its title. `calendar::point_at` gives the point of a time in the hours found by `hours_id()`, for driving drags without working out the layout by hand. Set `with_double_click` to a long interval in tests, so two presses always make a double click however busy the machine is.
