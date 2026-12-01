#![cfg(feature = "accordion")]

use iced::Element;
use iced::widget::text;
use iced_cube::layout::accordion::{Event, Mode, State, accordion};
use iced_test::simulator;

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Accordion(Event<u8>),
}

fn view(state: &State<u8>) -> Element<'_, Message> {
    accordion(state)
        .item(1, "Shipping", text("Ships in two days."))
        .item(2, "Returns", text("Return within 30 days."))
        .on_event(Message::Accordion)
        .into()
}

#[test]
fn clicking_headers_emits_toggle() {
    let state = State::new(Mode::Single);
    let mut ui = simulator(view(&state));
    ui.click("Shipping").expect("Shipping header is rendered");
    ui.click("Returns").expect("Returns header is rendered");

    let messages: Vec<_> = ui.into_messages().collect();
    assert_eq!(
        messages,
        vec![
            Message::Accordion(Event::Toggle(1)),
            Message::Accordion(Event::Toggle(2)),
        ]
    );
}

#[test]
fn content_is_rendered_only_while_open() {
    let closed = State::new(Mode::Single);
    let mut ui = simulator(view(&closed));
    assert!(ui.find("Ships in two days.").is_err());

    let open = State::new(Mode::Single).with_open(1);
    let mut ui = simulator(view(&open));
    assert!(ui.find("Ships in two days.").is_ok());
    assert!(ui.find("Return within 30 days.").is_err());
}

#[test]
fn clicking_the_open_header_closes_it() {
    let mut state = State::new(Mode::Multiple).with_open(1).with_open(2);
    let messages: Vec<_> = {
        let mut ui = simulator(view(&state));
        ui.click("Shipping").expect("Shipping header is rendered");
        ui.into_messages().collect()
    };
    for Message::Accordion(event) in messages {
        let _ = state.update(event);
    }
    assert_eq!(state.open(), [2]);
}

#[test]
fn headers_without_a_handler_are_disabled() {
    let state = State::new(Mode::Single);
    let element: Element<'_, Message> = accordion(&state).item(1, "Shipping", text("Body")).into();
    let mut ui = simulator(element);
    ui.click("Shipping").expect("Shipping header is rendered");
    assert_eq!(ui.into_messages().count(), 0);
}

mod support;

use iced::Point;
use iced::keyboard::{Key, Modifiers, key::Named};
use iced::widget::column;
use iced_cube::Chord;
use iced_cube::layout::accordion::{self, Action};

#[derive(Debug, Clone)]
enum Keyed {
    Accordion(Event<u8>),
    Typed,
}

const SECTIONS: [u8; 3] = [1, 2, 3];
const FIELD: &str = "field";

/// Three sections, the first holding a text input, with another text input
/// after them, so Tab has somewhere to go.
fn keyed_view(state: &State<u8>) -> Element<'_, Keyed> {
    column![
        accordion(state)
            .item(
                1,
                "Shipping",
                iced::widget::text_input("", "")
                    .id(FIELD)
                    .on_input(|_| Keyed::Typed),
            )
            .item(2, "Returns", text("Return within 30 days."))
            .item(3, "Support", text("Email us."))
            .on_event(Keyed::Accordion),
        iced::widget::text_input("", "").on_input(|_| Keyed::Typed),
    ]
    .into()
}

fn keyed_update(state: &mut State<u8>, message: Keyed) {
    if let Keyed::Accordion(event) = message {
        let _ = state.update(event);
    }
}

/// Inside the first header, "Shipping".
const FIRST_HEADER: Point = Point::new(20.0, 20.0);

fn named(named: Named) -> Key {
    Key::Named(named)
}

#[test]
fn keys_act_only_after_a_header_is_pressed() {
    let mut ui = support::Harness::new(State::new(Mode::Single), keyed_view, keyed_update);
    assert!(!ui.tap(named(Named::ArrowDown)), "not pressed yet");
    assert!(ui.state.open().is_empty());

    ui.click(FIRST_HEADER);
    assert_eq!(ui.state.open(), [1]);
    // The pressed header hands focus to the next one, which Enter opens.
    assert!(ui.tap(named(Named::ArrowDown)));
    assert_eq!(ui.state.open(), [1], "moving focus opens nothing");
    ui.tap(named(Named::Enter));
    assert_eq!(ui.state.open(), [2]);

    // A press elsewhere hands the keys back to the rest of the app.
    ui.click(Point::new(20.0, 590.0));
    assert!(!ui.tap(named(Named::ArrowDown)));
    assert!(!ui.tap(named(Named::Enter)));
    assert_eq!(ui.state.open(), [2]);
}

#[test]
fn up_and_down_move_focus_between_headers_and_wrap() {
    let mut ui = support::Harness::new(
        State::new(Mode::Multiple).with_open(1),
        keyed_view,
        keyed_update,
    );
    ui.focus_next();
    // The open section's field is skipped: only headers are stops.
    assert!(ui.tap(named(Named::ArrowDown)));
    ui.tap(named(Named::Enter));
    assert_eq!(ui.state.open(), [1, 2]);

    ui.tap(named(Named::ArrowDown));
    ui.tap(named(Named::ArrowDown));
    ui.tap(named(Named::Space));
    assert_eq!(ui.state.open(), [2], "wraps round to the first header");

    ui.tap(named(Named::ArrowUp));
    ui.tap(named(Named::Enter));
    assert_eq!(ui.state.open(), [2, 3], "wraps back to the last header");
}

#[test]
fn home_and_end_move_focus_to_the_first_and_last_headers() {
    let mut ui = support::Harness::new(State::new(Mode::Multiple), keyed_view, keyed_update);
    ui.focus_next();
    assert!(ui.tap(named(Named::End)));
    ui.tap(named(Named::Enter));
    assert_eq!(ui.state.open(), [3]);

    assert!(ui.tap(named(Named::Home)));
    ui.tap(named(Named::Enter));
    assert_eq!(ui.state.open(), [3, 1]);
}

#[test]
fn tab_carries_on_from_the_header_focus_moved_to() {
    let mut ui = support::Harness::new(State::new(Mode::Single), keyed_view, keyed_update);
    ui.focus_next();
    ui.tap(named(Named::End));
    // From the last header, Tab reaches the field after the accordion.
    ui.focus_next();
    assert!(!ui.tap(named(Named::ArrowDown)));
    assert!(!ui.tap(named(Named::Enter)));
    assert!(ui.state.open().is_empty());
}

#[test]
fn tab_reaches_each_header_and_tab_away_takes_the_keys() {
    let mut ui = support::Harness::new(State::new(Mode::Single), keyed_view, keyed_update);
    ui.focus_next();
    assert!(ui.tap(named(Named::Enter)));
    assert_eq!(ui.state.open(), [1]);

    // The open section's field, then the other two headers, then the
    // field after the accordion.
    for _ in 0..4 {
        ui.focus_next();
    }
    assert!(!ui.tap(named(Named::ArrowDown)));
    assert_eq!(ui.state.open(), [1], "the text input has the keys now");
}

#[test]
fn enter_and_space_open_and_close_the_focused_header() {
    let mut ui = support::Harness::new(State::new(Mode::Multiple), keyed_view, keyed_update);
    ui.focus_next();
    assert!(ui.tap(named(Named::Enter)));
    assert_eq!(ui.state.open(), [1]);
    assert!(ui.tap(named(Named::Space)));
    assert!(ui.state.open().is_empty());

    // The open section's field, then the second header.
    ui.tap(named(Named::Enter));
    ui.focus_next();
    ui.focus_next();
    ui.tap(named(Named::Space));
    assert_eq!(ui.state.open(), [1, 2]);
}

#[test]
fn arrows_in_a_section_stay_with_its_content() {
    let mut ui = support::Harness::new(State::new(Mode::Single), keyed_view, keyed_update);
    ui.click(FIRST_HEADER);
    assert_eq!(ui.state.open(), [1]);
    // Focus moving into the open section's field takes the keys from the
    // header.
    ui.focus(FIELD);
    ui.tap(named(Named::ArrowDown));
    assert_eq!(ui.state.open(), [1]);
}

#[test]
fn a_changed_keymap_is_used() {
    fn view(state: &State<u8>) -> Element<'_, Keyed> {
        let keymap = accordion::default_keymap()
            .unbind(&Chord::named(Named::ArrowDown))
            .bind(Chord::character('j'), Action::Next);
        accordion(state)
            .item(1, "Shipping", text("Ships in two days."))
            .item(2, "Returns", text("Return within 30 days."))
            .keymap(keymap)
            .on_event(Keyed::Accordion)
            .into()
    }
    let mut ui = support::Harness::new(State::new(Mode::Single), view, keyed_update);
    ui.focus_next();
    assert!(!ui.tap(named(Named::ArrowDown)));
    ui.tap(support::letter('j'));
    assert_eq!(ui.state.open(), [1]);
}

#[test]
fn headers_without_a_handler_take_no_keys() {
    fn view(state: &State<u8>) -> Element<'_, Keyed> {
        accordion(state).item(1, "Shipping", text("Body")).into()
    }
    let mut ui = support::Harness::new(State::new(Mode::Single), view, keyed_update);
    ui.focus_next();
    ui.click(FIRST_HEADER);
    assert!(!ui.tap(named(Named::ArrowDown)));
    assert!(ui.state.open().is_empty());
}

/// Presses `key` as an app wired for app-wide shortcuts sees it: a press no
/// widget captured goes to `State::key_events` with `app_keymap()`.
fn app_press(ui: &mut support::Harness<State<u8>, Keyed>, modifiers: Modifiers, key: Key) {
    if ui.press(modifiers, key.clone()) {
        return;
    }
    let key = iced_cube::keys::Event { key, modifiers };
    for event in ui
        .state
        .key_events(&accordion::app_keymap(), &SECTIONS, &key)
    {
        let _ = ui.state.update(event);
    }
}

#[test]
fn app_wide_chords_expand_and_collapse_once_wherever_focus_is() {
    let mut ui = support::Harness::new(State::new(Mode::Multiple), keyed_view, keyed_update);
    let chord = Modifiers::CTRL | Modifiers::SHIFT;

    app_press(&mut ui, chord, named(Named::ArrowDown));
    assert_eq!(ui.state.open(), [1, 2, 3], "nothing focused");

    // A pressed header resolves the chord itself and captures it, so the
    // app's keymap never sees it.
    ui.click(FIRST_HEADER);
    assert_eq!(ui.state.open(), [2, 3]);
    app_press(&mut ui, chord, named(Named::ArrowUp));
    assert!(ui.state.open().is_empty(), "header pressed");

    ui.click(Point::new(20.0, 590.0));
    app_press(&mut ui, Modifiers::empty(), named(Named::ArrowDown));
    assert!(ui.state.open().is_empty(), "plain arrows are not app-wide");
}

#[derive(Debug, Default)]
struct Nested {
    outer: State<u8>,
    inner: State<u8>,
}

#[derive(Debug, Clone)]
enum NestedMessage {
    Outer(Event<u8>),
    Inner(Event<u8>),
}

/// An accordion whose open first section holds another accordion.
fn nested_view(state: &Nested) -> Element<'_, NestedMessage> {
    accordion(&state.outer)
        .item(
            1,
            "Shipping",
            accordion(&state.inner)
                .item(1, "Rates", text("By weight."))
                .item(2, "Carriers", text("Two of them."))
                .on_event(NestedMessage::Inner),
        )
        .item(2, "Returns", text("Return within 30 days."))
        .item(3, "Support", text("Email us."))
        .on_event(NestedMessage::Outer)
        .into()
}

fn nested_update(state: &mut Nested, message: NestedMessage) {
    let _ = match message {
        NestedMessage::Outer(event) => state.outer.update(event),
        NestedMessage::Inner(event) => state.inner.update(event),
    };
}

#[test]
fn a_nested_accordion_keeps_its_own_headers() {
    let state = || Nested {
        outer: State::new(Mode::Multiple).with_open(1),
        inner: State::new(Mode::Multiple),
    };
    let mut ui = support::Harness::new(state(), nested_view, nested_update);
    ui.focus_next();
    ui.tap(named(Named::ArrowDown));
    ui.tap(named(Named::Enter));
    assert_eq!(
        ui.state.outer.open(),
        [1, 2],
        "the inner headers are skipped"
    );
    assert!(ui.state.inner.open().is_empty());

    // Tab reaches the inner first header straight after the outer first.
    let mut ui = support::Harness::new(state(), nested_view, nested_update);
    ui.focus_next();
    ui.focus_next();
    ui.tap(named(Named::ArrowDown));
    ui.tap(named(Named::ArrowDown));
    ui.tap(named(Named::Enter));
    assert_eq!(ui.state.inner.open(), [1], "wraps within the inner group");
    ui.tap(named(Named::End));
    ui.tap(named(Named::Enter));
    assert_eq!(ui.state.inner.open(), [1, 2]);
    assert_eq!(ui.state.outer.open(), [1]);
}

#[cfg(feature = "icedwright")]
#[path = "support/semantic.rs"]
mod semantic;

#[cfg(feature = "icedwright")]
#[test]
fn headers_report_expanded_buttons_controlling_their_regions() {
    let state = State::new(Mode::Single).with_open(1);
    assert_eq!(
        semantic::yaml(view(&state)),
        "- button \"Shipping\" [disabled=false] [expanded] [focused=false] [focusable]:\n  - text: Shipping\n\
         - region \"Shipping\":\n  - text: Ships in two days.\n\
         - button \"Returns\" [disabled=false] [expanded=false] [focused=false] [focusable]:\n  - text: Returns\n"
    );
    let disabled: Element<'_, Message> = accordion(&state).item(2, "Returns", text("Body")).into();
    assert_eq!(
        semantic::yaml(disabled),
        "- button \"Returns\" [disabled] [expanded=false]:\n  - text: Returns\n",
        "headers without a handler take no focus"
    );
}
