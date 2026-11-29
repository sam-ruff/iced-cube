//! Entries in colours of their own, their separate move and remove
//! permissions, and the read-only entry form, as icedwright finds them:
//! by role and name in the tree the calendar reports, acted on at the
//! bounds it reports, with presses counted on a virtual clock.
#![cfg(all(feature = "icedwright", feature = "calendar"))]

use std::cell::Cell;
use std::time::{Duration, Instant, SystemTime};

use iced::keyboard::{self, Key, key::Named};
use iced::{Color, Element, Event as Input, Point, Theme, mouse};
use iced_cube::data::calendar::editor::{self, editor};
use iced_cube::data::calendar::{
    Allow, Draft, Entries, Entry, EntryId, Event, Output, Repeat, Selection, State, Tone, View,
    When, calendar, default_keymap, instant,
};
use iced_test::simulator::{tap_key, typewrite};
use icedwright_locator::{
    Locator, Scope, StateName, StateValue, TextMatch, get_by_role, get_by_text, of_type, resolve,
    role,
};
use icedwright_semantics::{Node, SemanticTree, Value};
use jiff::Timestamp;
use jiff::civil::{Date, date, time};
use jiff::tz::TimeZone;

#[path = "support/semantic.rs"]
mod semantic;

const KIND: &str = "iced_cube::calendar";
const TEAL: Color = Color::from_rgb8(0x0f, 0x76, 0x6e);
const PURPLE: Color = Color::from_rgb8(0x8e, 0x24, 0xaa);

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Calendar(Event),
    Form(editor::Event),
    Save,
}

thread_local! {
    static NOW: Cell<Option<Instant>> = const { Cell::new(None) };
}

fn virtual_now() -> Instant {
    NOW.with(|now| match now.get() {
        Some(at) => at,
        None => {
            let start = Instant::now();
            now.set(Some(start));
            start
        }
    })
}

fn system_now() -> SystemTime {
    SystemTime::UNIX_EPOCH
}

/// Counts presses on this thread's virtual clock, which only moves when
/// [`later`] moves it.
fn virtual_clock() {
    icedwright_probe::time::install(virtual_now, system_now);
}

/// Moves the virtual clock past any double click.
fn later() {
    let next = virtual_now() + Duration::from_secs(60);
    NOW.with(|now| now.set(Some(next)));
}

fn at(day: i8, hour: i8, minute: i8) -> Timestamp {
    instant(
        date(2026, 11, day),
        time(hour, minute, 0, 0),
        &TimeZone::UTC,
    )
}

fn day(day: i8) -> Date {
    date(2026, 11, day)
}

/// Thursday 19 November 2026, today: a stand-up in teal and a design
/// review in the success tone.
fn coloured(view: View) -> State {
    let entries = Entries::utc().with([
        Entry::new(EntryId(1), "Stand-up", at(19, 9, 0), at(19, 10, 0)).colour(TEAL),
        Entry::new(EntryId(2), "Design review", at(19, 14, 0), at(19, 15, 0)).tone(Tone::Success),
    ]);
    State::new(day(19)).with_entries(entries).with_view(view)
}

/// The week of the 16th with one entry, "Board", on Wednesday the 18th
/// from 10:00 to 11:00, built by `entry` from its id, title and times.
fn board(view: View, allow: Allow, entry: impl Fn(Entry) -> Entry) -> State {
    let board = entry(Entry::new(
        EntryId(4),
        "Board",
        at(18, 10, 0),
        at(18, 11, 0),
    ));
    State::new(day(19))
        .with_entries(Entries::utc().with([board]))
        .with_view(view)
        .with_allow(allow)
}

fn view(state: &State) -> Element<'_, Message> {
    calendar(state)
        .hours(8..18)
        .on_event(Message::Calendar)
        .into()
}

/// The calendar's own button for the entry titled `title`.
fn entry_button(title: &str) -> Locator<role::Button> {
    get_by_role(role::Button)
        .and(of_type(KIND))
        .name(TextMatch::exact(title))
}

fn node<'t, R: icedwright_locator::RoleKind>(
    tree: &'t SemanticTree,
    locator: &Locator<R>,
) -> &'t Node {
    let Some(node) = resolve(tree, locator).ok().and_then(|id| tree.get(id)) else {
        panic!("nothing matches {locator:?}");
    };
    node
}

fn centre(node: &Node) -> Point {
    Point::new(
        node.bounds.x + node.bounds.width / 2.0,
        node.bounds.y + node.bounds.height / 2.0,
    )
}

fn prop<'n>(node: &'n Node, key: &str) -> Option<&'n str> {
    node.props.get(key).map(String::as_str)
}

/// Delivers `events` with the pointer at `point` and returns what they
/// sent.
fn at_point(
    recorder: &mut semantic::Recorder,
    element: Element<'_, Message>,
    point: Point,
    events: impl IntoIterator<Item = Input>,
) -> Vec<Message> {
    let mut sent = vec![Input::Mouse(mouse::Event::CursorMoved { position: point })];
    sent.extend(events);
    recorder.events(element, mouse::Cursor::Available(point), &sent)
}

fn press() -> Input {
    Input::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
}

fn release() -> Input {
    Input::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
}

/// Drags from `from` to `to` through the point half way, as a pointer
/// travels, and returns the calendar events it sent.
fn drag(state: &State, from: Point, to: Point) -> Vec<Event> {
    later();
    let mut recorder = semantic::Recorder::default();
    let half = Point::new((from.x + to.x) / 2.0, (from.y + to.y) / 2.0);
    let mut sent = at_point(&mut recorder, view(state), from, [press()]);
    sent.extend(at_point(&mut recorder, view(state), half, []));
    sent.extend(at_point(&mut recorder, view(state), to, [release()]));
    sent.into_iter()
        .filter_map(|message| match message {
            Message::Calendar(event) => Some(event),
            _ => None,
        })
        .collect()
}

/// Drags "Board" onto Friday the 20th in the month, then two hours later
/// in the week, applies what both drags sent and returns it.
fn drag_board(state: &mut State) -> Vec<Event> {
    let _ = state.update(Event::Show(View::Month));
    let tree = semantic::Recorder::default().tree(view(state));
    let from = centre(node(&tree, &entry_button("Board")));
    let to = centre(node(&tree, &get_by_text(TextMatch::exact("20"))));
    let mut sent = drag(state, from, to);
    for event in &sent {
        let _ = state.update(event.clone());
    }

    let _ = state.update(Event::Show(View::Week));
    let tree = semantic::Recorder::default().tree(view(state));
    let hour = centre(node(&tree, &get_by_text(TextMatch::exact("10:00")))).y
        - centre(node(&tree, &get_by_text(TextMatch::exact("09:00")))).y;
    let from = centre(node(&tree, &entry_button("Board")));
    let to = Point::new(from.x, from.y + 2.0 * hour);
    let week = drag(state, from, to);
    for event in &week {
        let _ = state.update(event.clone());
    }
    sent.extend(week);
    sent
}

fn moves(sent: &[Event]) -> bool {
    sent.iter()
        .any(|event| matches!(event, Event::MoveDays { .. } | Event::Reschedule { .. }))
}

fn when_of_board(state: &State) -> Option<When> {
    state.entries().get(EntryId(4)).map(Entry::when)
}

/// Selects the board meeting wherever it now starts.
fn select_board(state: &mut State) {
    let Some(When::Timed { start, .. }) = when_of_board(state) else {
        panic!("the board meeting is gone");
    };
    let _ = state.update(Event::Press(Selection::Entry {
        entry: EntryId(4),
        start,
    }));
}

/// What `key` does to `state` through the calendar's default keymap.
fn key(state: &mut State, key: Named) -> Option<Output> {
    let action = default_keymap().resolve(&Key::Named(key), keyboard::Modifiers::default())?;
    let event = action.event(state)?;
    state.update(event)
}

/// What the board meeting reports as, what dragging it and the arrow keys
/// do, then what Delete does, checked against whether it may move and be
/// removed.
fn check_board(mut state: State, movable: bool, removable: bool) {
    virtual_clock();
    let flags = |state: &State| {
        let tree = semantic::Recorder::default().tree(view(state));
        let board = node(&tree, &entry_button("Board"));
        (
            prop(board, "movable").map(str::to_owned),
            prop(board, "removable").map(str::to_owned),
        )
    };
    let reported = (
        (!movable).then(|| "false".to_owned()),
        (!removable).then(|| "false".to_owned()),
    );
    assert_eq!(flags(&state), reported);

    let before = when_of_board(&state);
    let sent = drag_board(&mut state);
    assert_eq!(moves(&sent), movable, "{sent:?}");
    if movable {
        // Onto the Friday, then two hours later.
        assert_eq!(
            when_of_board(&state),
            Some(When::timed(at(20, 12, 0), at(20, 13, 0)))
        );
    } else {
        assert_eq!(when_of_board(&state), before);
    }

    // The arrows move the selected day, never the entry.
    let after_drags = when_of_board(&state);
    select_board(&mut state);
    for arrow in [
        Named::ArrowRight,
        Named::ArrowDown,
        Named::ArrowLeft,
        Named::ArrowUp,
    ] {
        let _ = key(&mut state, arrow);
        assert_eq!(when_of_board(&state), after_drags, "{arrow:?}");
    }
    let Some(When::Timed { start, .. }) = after_drags else {
        panic!("the board meeting is gone");
    };
    let shifted = state.update(Event::MoveDays {
        entry: EntryId(4),
        start,
        days: 1,
    });
    assert_eq!(shifted.is_some(), movable);
    if shifted.is_some() {
        let _ = state.update(Event::MoveDays {
            entry: EntryId(4),
            start: start + jiff::SignedDuration::from_hours(24),
            days: -1,
        });
    }

    select_board(&mut state);
    let deleted = key(&mut state, Named::Delete);
    assert_eq!(
        matches!(deleted, Some(Output::Changed(_))),
        removable,
        "{deleted:?}"
    );
    assert_eq!(state.entries().get(EntryId(4)).is_some(), !removable);
    let tree = semantic::Recorder::default().tree(view(&state));
    assert_eq!(entry_button("Board").count(&tree), usize::from(!removable));
}

#[test]
fn an_entry_in_a_colour_of_its_own_reports_it_in_every_view() {
    for shown in [
        View::Month,
        View::Week,
        View::Day,
        View::FourDays,
        View::Agenda,
    ] {
        let state = coloured(shown);
        let tree = semantic::Recorder::default().tree(view(&state));
        let stand_up = node(&tree, &entry_button("Stand-up"));
        assert_eq!(prop(stand_up, "colour"), Some("#0f766e"), "{shown:?}");
        let review = node(&tree, &entry_button("Design review"));
        assert_eq!(prop(review, "colour"), None, "{shown:?}");
        // Both may still be moved and removed.
        for entry in [stand_up, review] {
            assert_eq!(prop(entry, "movable"), None, "{shown:?}");
            assert_eq!(prop(entry, "removable"), None, "{shown:?}");
        }
    }
}

#[test]
fn a_selected_entry_is_filled_with_its_own_colour() {
    for theme in [Theme::Light, Theme::Dark] {
        let mut state = coloured(View::Week);
        let _ = state.update(Event::Press(Selection::Entry {
            entry: EntryId(1),
            start: at(19, 9, 0),
        }));
        let mut recorder = semantic::Recorder::default();
        let tree = recorder.tree(view(&state));
        let pixels = recorder.screenshot(view(&state), &theme);
        let stand_up = node(&tree, &entry_button("Stand-up"));
        assert_eq!(prop(stand_up, "selected"), Some("true"));
        assert_eq!(
            pixels.most_common(stand_up.bounds),
            Some([0x0f, 0x76, 0x6e]),
            "{theme:?}"
        );
        let review = node(&tree, &entry_button("Design review"));
        assert_ne!(
            pixels.most_common(review.bounds),
            Some([0x0f, 0x76, 0x6e]),
            "{theme:?}"
        );
    }
}

#[test]
fn an_entry_that_cannot_move_stays_put_but_can_be_deleted() {
    check_board(
        board(View::Month, Allow::ALL, |entry| entry.movable(false)),
        false,
        true,
    );
}

#[test]
fn an_entry_that_cannot_be_removed_moves_but_delete_does_nothing() {
    check_board(
        board(View::Month, Allow::ALL, |entry| entry.removable(false)),
        true,
        false,
    );
}

#[test]
fn a_locked_entry_neither_moves_nor_is_deleted() {
    check_board(
        board(View::Month, Allow::ALL, |entry| entry.locked(true)),
        false,
        false,
    );
    // Locked wins over permissions given back.
    check_board(
        board(View::Month, Allow::ALL, |entry| {
            entry.locked(true).movable(true).removable(true)
        }),
        false,
        false,
    );
}

#[test]
fn what_the_calendar_allows_limits_every_entry() {
    let no_drags = Allow {
        reschedule: false,
        ..Allow::ALL
    };
    let no_removing = Allow {
        remove: false,
        ..Allow::ALL
    };
    check_board(board(View::Month, no_drags, |entry| entry), false, true);
    check_board(board(View::Month, no_removing, |entry| entry), true, false);
    check_board(board(View::Month, Allow::NONE, |entry| entry), false, false);
    // Each limit adds to the entry's own.
    check_board(
        board(View::Month, no_removing, |entry| entry.movable(false)),
        false,
        false,
    );

    // Allowing everything again gives the entry back its own permissions.
    let mut state = board(View::Month, Allow::NONE, |entry| entry.removable(false));
    state.set_allow(Allow::ALL);
    check_board(state, true, false);
}

/// The board meeting of the form tests: every two weeks, six times, in a
/// colour the app names "Team", with a location and notes.
fn shared() -> editor::State {
    let entry = Entry::new(EntryId(8), "Board meeting", at(19, 11, 0), at(19, 12, 30))
        .repeat(Repeat::weekly().interval(2).count(6))
        .colour(PURPLE)
        .location("Room 4")
        .notes("Bring the figures");
    editor::State::edit(&entry, &TimeZone::UTC).with_colour_label("Team")
}

fn read_only(state: &editor::State) -> Element<'_, Message> {
    editor(state)
        .on_event(Message::Form)
        .on_submit(Message::Save)
        .read_only(true)
        .into()
}

fn editable(state: &editor::State) -> Element<'_, Message> {
    editor(state)
        .on_event(Message::Form)
        .on_submit(Message::Save)
        .into()
}

#[test]
fn the_read_only_form_is_read_only_content_with_a_row_for_each_part() {
    let state = shared();
    assert_eq!(
        semantic::yaml(read_only(&state)),
        r##"- group "Board meeting" [readonly]:
  - heading "Board meeting"
  - group "When" [readonly]:
    - text: When
    - text: Thu 19 Nov 2026, 11:00 to 12:30
  - group "Repeats" [readonly]:
    - text: Repeats
    - text: Every 2 weeks, 6 times
  - group "Colour" [readonly] [prop:colour="#8e24aa"]:
    - text: Colour
    - text: Team
  - group "Where" [readonly]:
    - text: Where
    - text: Room 4
  - group "Notes" [readonly]:
    - text: Notes
    - text: Bring the figures
"##
    );

    let tree = semantic::Recorder::default().tree(read_only(&state));
    let form = get_by_role(role::Group)
        .and(of_type(KIND))
        .name(TextMatch::exact("Board meeting"))
        .has_state(StateName::Readonly, StateValue::Bool(true));
    assert_eq!(form.count(&tree), 1);
    for part in ["When", "Repeats", "Colour", "Where", "Notes"] {
        let row = form
            .clone()
            .get_by_role(role::Group)
            .name(TextMatch::exact(part))
            .has_state(StateName::Readonly, StateValue::Bool(true));
        assert_eq!(row.count(&tree), 1, "{part}");
    }
    // Nothing takes focus or input.
    assert!(
        tree.iter().all(|node| !node.states.focusable),
        "{}",
        semantic::write(&tree)
    );
}

#[test]
fn the_read_only_form_leaves_out_rows_that_say_nothing() {
    let entry = Entry::all_day(EntryId(9), " ", date(2026, 11, 19), date(2026, 11, 19));
    let state = editor::State::edit(&entry, &TimeZone::UTC);
    assert_eq!(
        semantic::yaml(read_only(&state)),
        r#"- group "(No title)" [readonly]:
  - heading "(No title)"
  - group "When" [readonly]:
    - text: When
    - text: Thu 19 Nov 2026, all day
  - group "Colour" [readonly]:
    - text: Colour
    - text: Default
"#
    );

    // A span over days names both ends.
    let entry = Entry::all_day(
        EntryId(9),
        "Offsite",
        date(2026, 11, 19),
        date(2026, 11, 21),
    );
    let state = editor::State::edit(&entry, &TimeZone::UTC);
    let tree = semantic::Recorder::default().tree(read_only(&state));
    for (part, value) in [
        ("Starts", "Thu 19 Nov 2026, all day"),
        ("Ends", "Sat 21 Nov 2026"),
    ] {
        let row = get_by_role(role::Group).name(TextMatch::exact(part));
        assert_eq!(row.clone().count(&tree), 1, "{part}");
        assert_eq!(
            row.get_by_text(TextMatch::exact(value)).count(&tree),
            1,
            "{part}"
        );
    }
    assert_eq!(
        get_by_role(role::Group)
            .name(TextMatch::exact("When"))
            .count(&tree),
        0
    );
}

#[test]
fn the_read_only_form_sends_nothing_wherever_it_is_pressed() {
    virtual_clock();
    let state = shared();
    let tree = semantic::Recorder::default().tree(read_only(&state));
    let mut recorder = semantic::Recorder::default();
    let mut sent = Vec::new();
    for node in tree.iter() {
        later();
        sent.extend(at_point(
            &mut recorder,
            read_only(&state),
            centre(node),
            [press(), release()],
        ));
        sent.extend(
            recorder.events(
                read_only(&state),
                mouse::Cursor::Available(centre(node)),
                &tap_key(Key::Named(Named::Enter), None)
                    .chain(tap_key(Key::Named(Named::Tab), None))
                    .chain(typewrite("x"))
                    .collect::<Vec<_>>(),
            ),
        );
    }
    assert_eq!(sent, []);
}

/// The colour menu of the editable form.
fn colour_menu() -> Locator<role::ComboBox> {
    get_by_role(role::ComboBox).name(TextMatch::exact("Colour"))
}

/// The value the colour menu shows.
fn shown_colour(tree: &SemanticTree) -> Option<String> {
    match &node(tree, &colour_menu()).value {
        Some(Value::Text(value)) => Some(value.clone()),
        _ => None,
    }
}

/// Opens the colour menu, picks `choice`, applies what it sent and
/// returns the names of the colours the open menu listed.
fn pick_colour(state: &mut editor::State, choice: &str) -> Vec<String> {
    later();
    let mut recorder = semantic::Recorder::default();
    let tree = recorder.tree(editable(state));
    let menu = centre(node(&tree, &colour_menu()));
    let sent = at_point(&mut recorder, editable(state), menu, [press(), release()]);
    assert_eq!(sent, []);
    let open = recorder.tree(editable(state));
    let listed = colour_menu()
        .get_by_role(role::ListOption)
        .all(&open)
        .filter_map(|option| node(&open, &option).name.clone())
        .collect();
    later();
    let option = colour_menu()
        .get_by_role(role::ListOption)
        .name(TextMatch::exact(choice));
    let point = centre(node(&open, &option));
    for message in at_point(&mut recorder, editable(state), point, [press(), release()]) {
        if let Message::Form(event) = message {
            state.update(event);
        }
    }
    listed
}

#[test]
fn the_colour_menu_keeps_a_named_custom_colour_after_a_tone_is_picked() {
    virtual_clock();
    let mut state = shared();
    let tree = semantic::Recorder::default().tree(editable(&state));
    assert_eq!(shown_colour(&tree).as_deref(), Some("Team"));

    let tones = ["Default", "Neutral", "Green", "Amber", "Red"];
    let listed = pick_colour(&mut state, "Green");
    assert_eq!(listed, [&["Team"][..], &tones[..]].concat());
    assert_eq!((state.colour(), state.tone()), (None, Tone::Success));
    let tree = semantic::Recorder::default().tree(editable(&state));
    assert_eq!(shown_colour(&tree).as_deref(), Some("Green"));

    // The custom colour is still listed first, and picking it brings it
    // back under its name.
    let listed = pick_colour(&mut state, "Team");
    assert_eq!(listed, [&["Team"][..], &tones[..]].concat());
    assert_eq!(state.colour(), Some(PURPLE));
    let tree = semantic::Recorder::default().tree(editable(&state));
    assert_eq!(shown_colour(&tree).as_deref(), Some("Team"));
    let saved = state.entry(EntryId(99));
    assert_eq!(saved.colour_of(), Some(PURPLE));
}

#[test]
fn saving_the_form_keeps_the_entry_permissions() {
    virtual_clock();
    let flags = |entry: &Entry| (entry.is_movable(), entry.is_removable(), entry.is_locked());
    let opened = Entry::new(EntryId(4), "Board", at(18, 10, 0), at(18, 11, 0));
    for entry in [
        opened.clone().movable(false),
        opened.clone().removable(false),
        opened.clone().movable(false).removable(false),
        opened.clone().locked(true),
    ] {
        let mut state = editor::State::edit(&entry, &TimeZone::UTC);
        let mut recorder = semantic::Recorder::default();
        let tree = recorder.tree(editable(&state));
        let title = get_by_role(role::TextBox).name(TextMatch::exact("Add a title"));
        let field = centre(node(&tree, &title));
        later();
        let mut sent = at_point(&mut recorder, editable(&state), field, [press(), release()]);
        sent.extend(recorder.events(
            editable(&state),
            mouse::Cursor::Available(field),
            &typewrite(" moved").collect::<Vec<_>>(),
        ));
        for message in &sent {
            if let Message::Form(event) = message {
                state.update(event.clone());
            }
        }
        let submitted = recorder.events(
            editable(&state),
            mouse::Cursor::Available(field),
            &tap_key(Key::Named(Named::Enter), None).collect::<Vec<_>>(),
        );
        assert_eq!(submitted, [Message::Save]);

        let saved = state.entry(EntryId(99));
        assert_eq!(saved.title(), "Board moved");
        assert_eq!(saved.id(), EntryId(4));
        assert_eq!(flags(&saved), flags(&entry), "{entry:?}");
    }

    // A new entry from a draft may be moved and removed.
    let draft = Draft {
        when: When::timed(at(18, 10, 0), at(18, 11, 0)),
    };
    let saved = editor::State::new(&draft, &TimeZone::UTC).entry(EntryId(99));
    assert_eq!(flags(&saved), (true, true, false));
}
