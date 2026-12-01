#![cfg(feature = "toggle-group")]

use iced::Element;
use iced::widget::column;
use iced_cube::primitives::toggle_group::{Event, State, Variant, item, toggle_group};
use iced_test::simulator;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Format {
    Bold,
    Italic,
    Underline,
}

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Group(Event<Format>),
}

fn items() -> [iced_cube::primitives::toggle_group::Item<Format>; 3] {
    [
        item(Format::Bold, "Bold"),
        item(Format::Italic, "Italic"),
        item(Format::Underline, "Underline").disabled(true),
    ]
}

fn view(state: &State<Format>, variant: Variant) -> Element<'_, Message> {
    toggle_group(state)
        .variant(variant)
        .on_event(Message::Group)
        .into()
}

#[test]
fn clicking_an_item_emits_toggle() {
    for variant in Variant::ALL {
        let state = State::multiple(items());
        let mut ui = simulator(view(&state, variant));
        ui.click("Italic").expect("Italic is rendered");
        ui.click("Bold").expect("Bold is rendered");
        let messages: Vec<_> = ui.into_messages().collect();
        assert_eq!(
            messages,
            vec![
                Message::Group(Event::Toggle(Format::Italic)),
                Message::Group(Event::Toggle(Format::Bold)),
            ],
            "{variant:?}"
        );
    }
}

#[test]
fn disabled_items_emit_nothing() {
    let state = State::single(items());
    let mut ui = simulator(view(&state, Variant::Outline));
    ui.click("Underline").expect("Underline is still rendered");
    assert_eq!(ui.into_messages().count(), 0);
}

#[test]
fn emitted_messages_drive_single_and_multiple_state() {
    for (mut state, expected) in [
        (State::single(items()), vec![Format::Italic]),
        (State::multiple(items()), vec![Format::Bold, Format::Italic]),
    ] {
        let messages: Vec<_> = {
            let mut ui = simulator(view(&state, Variant::Default));
            ui.click("Bold").expect("Bold is rendered");
            ui.click("Italic").expect("Italic is rendered");
            ui.into_messages().collect()
        };
        for Message::Group(event) in messages {
            let _ = state.update(event);
        }
        assert_eq!(state.selected(), expected);
    }
}

#[test]
fn a_group_without_a_handler_is_disabled() {
    let state = State::single(items());
    let element: Element<'_, Message> = toggle_group(&state).into();
    let mut ui = simulator(element);
    ui.click("Bold").expect("Bold is rendered");
    assert_eq!(ui.into_messages().count(), 0);
}

#[test]
fn labels_stay_on_one_line_in_a_narrow_container() {
    let state = State::single([item(0, "Left aligned"), item(1, "Right aligned")]);
    for variant in Variant::ALL {
        let element: Element<'_, u8> = column![toggle_group(&state).variant(variant)]
            .width(60)
            .into();
        let mut ui = simulator(element);
        for label in ["Left aligned", "Right aligned"] {
            let bounds = ui.find(label).expect("item is rendered").bounds();
            assert!(
                bounds.height < 24.0,
                "{variant:?} {label}: {}",
                bounds.height
            );
        }
        let left = ui.find("Left aligned").expect("first item").bounds();
        let right = ui.find("Right aligned").expect("second item").bounds();
        match variant {
            Variant::Default => assert!(right.y > left.y, "separate toggles wrap"),
            Variant::Outline => assert!(right.x > left.x + left.width, "segments share a row"),
        }
    }
}

#[test]
fn a_height_overrides_the_size_and_the_whole_height_takes_a_press() {
    let state = State::single(items());
    for variant in Variant::ALL {
        let element: Element<'_, Message> = column![
            toggle_group(&state)
                .variant(variant)
                .height(48.0)
                .on_event(Message::Group)
        ]
        .into();
        let mut ui = simulator(element);
        let label = ui.find("Bold").expect("Bold is rendered").bounds().center();
        // 20 above the label's centre is outside a 36 pixel item and inside a 48 pixel one.
        let at = iced::Point::new(label.x, label.y - 20.0);
        ui.point_at(at);
        let _ = ui.simulate([
            iced::Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left)),
            iced::Event::Mouse(iced::mouse::Event::ButtonReleased(
                iced::mouse::Button::Left,
            )),
        ]);
        assert_eq!(ui.into_messages().count(), 1, "{variant:?}");
    }
}

fn segmented(state: &State<Format>, variant: Variant) -> Element<'_, Message> {
    toggle_group(state)
        .variant(variant)
        .width(iced::Length::Fill)
        .on_event(Message::Group)
        .into()
}

#[test]
fn a_fill_width_shares_the_row_equally_with_centred_labels() {
    let state = State::single(items()).required(true);
    for variant in Variant::ALL {
        let mut ui = iced_test::Simulator::with_size(
            iced::Settings::default(),
            iced::Size::new(360.0, 200.0),
            segmented(&state, variant),
        );
        let centres: Vec<f32> = ["Bold", "Italic", "Underline"]
            .into_iter()
            .map(|label| ui.find(label).expect("rendered").bounds().center_x())
            .collect();
        let step = centres[1] - centres[0];
        assert!(
            (centres[2] - centres[1] - step).abs() < 1.5,
            "{variant:?} {centres:?}"
        );
        // Three equal items across about 360 pixels.
        assert!((step - 120.0).abs() < 4.0, "{variant:?} {centres:?}");
    }
}

#[test]
fn taps_toggle_items() {
    let state = State::single(items()).required(true);
    for variant in Variant::ALL {
        let mut ui = simulator(segmented(&state, variant));
        let at = ui.find("Italic").expect("rendered").bounds().center();
        let id = iced::touch::Finger(1);
        ui.point_at(at);
        let _ = ui.simulate([
            iced::Event::Touch(iced::touch::Event::FingerPressed { id, position: at }),
            iced::Event::Touch(iced::touch::Event::FingerLifted { id, position: at }),
        ]);
        let messages: Vec<_> = ui.into_messages().collect();
        assert_eq!(
            messages,
            vec![Message::Group(Event::Toggle(Format::Italic))],
            "{variant:?}"
        );
    }
}

#[cfg(feature = "button")]
#[test]
fn an_outlined_group_is_as_tall_as_a_button() {
    let state = State::single([item(0, "A")]);
    let element: Element<'_, u8> = column![
        toggle_group(&state).variant(Variant::Outline),
        iced_cube::button("B"),
    ]
    .into();
    let mut ui = simulator(element);
    let a = ui.find("A").expect("item").bounds();
    let b = ui.find("B").expect("button").bounds();
    assert_eq!(b.y - a.y, 36.0);
}

mod support;

use iced::Point;
use iced::keyboard::{Key, Modifiers, key::Named};
use iced_cube::Chord;
use iced_cube::keys::Keymap;
use iced_cube::primitives::toggle_group::{self, Action};

#[derive(Debug, Clone)]
enum Keyed {
    Group(Event<Format>),
    Typed,
}

fn single() -> State<Format> {
    State::single(items())
        .with_selected([Format::Bold])
        .required(true)
}

/// The group with a text input after it, so Tab has somewhere to go.
fn keyed_view(state: &State<Format>) -> Element<'_, Keyed> {
    column![
        toggle_group(state).on_event(Keyed::Group),
        iced::widget::text_input("", "").on_input(|_| Keyed::Typed),
    ]
    .into()
}

fn keyed_update(state: &mut State<Format>, message: Keyed) {
    if let Keyed::Group(event) = message {
        let _ = state.update(event);
    }
}

/// Inside the first item, "Bold".
const FIRST_ITEM: Point = Point::new(12.0, 12.0);

fn named(named: Named) -> Key {
    Key::Named(named)
}

#[test]
fn keys_act_only_after_the_group_is_pressed() {
    let mut ui = support::Harness::new(single(), keyed_view, keyed_update);
    assert!(!ui.tap(named(Named::ArrowRight)), "not pressed yet");
    assert_eq!(ui.state.selected_one(), Some(Format::Bold));

    ui.click(FIRST_ITEM);
    assert!(ui.tap(named(Named::ArrowRight)));
    assert_eq!(ui.state.selected_one(), Some(Format::Italic));
    // The disabled item is skipped on the way round.
    ui.tap(named(Named::ArrowRight));
    assert_eq!(ui.state.selected_one(), Some(Format::Bold));

    // A press elsewhere hands the keys back to the rest of the app.
    ui.click(Point::new(12.0, 500.0));
    assert!(!ui.tap(named(Named::ArrowLeft)));
    assert_eq!(ui.state.selected_one(), Some(Format::Bold));
}

#[test]
fn tab_focus_gives_the_group_its_keys_and_tab_away_takes_them() {
    let mut ui = support::Harness::new(single(), keyed_view, keyed_update);
    ui.focus_next();
    assert!(ui.tap(named(Named::ArrowLeft)));
    assert_eq!(ui.state.selected_one(), Some(Format::Italic));

    ui.focus_next();
    ui.tap(named(Named::ArrowLeft));
    assert_eq!(
        ui.state.selected_one(),
        Some(Format::Italic),
        "the text input has the keys now"
    );
}

#[test]
fn home_and_end_select_the_first_and_last_enabled_items() {
    let items = [
        item(Format::Bold, "Bold"),
        item(Format::Italic, "Italic"),
        item(Format::Underline, "Underline"),
    ];
    let mut ui = support::Harness::new(
        State::single(items).with_selected([Format::Italic]),
        keyed_view,
        keyed_update,
    );
    assert!(!ui.tap(named(Named::End)), "no keys yet");
    ui.focus_next();
    assert!(ui.tap(named(Named::End)));
    assert_eq!(ui.state.selected_one(), Some(Format::Underline));
    assert!(ui.tap(named(Named::Home)));
    assert_eq!(ui.state.selected_one(), Some(Format::Bold));

    // The disabled last item is skipped.
    let mut ui = support::Harness::new(single(), keyed_view, keyed_update);
    ui.click(FIRST_ITEM);
    ui.tap(named(Named::End));
    assert_eq!(ui.state.selected_one(), Some(Format::Italic));
}

#[test]
fn a_multiple_choice_group_takes_no_home_or_end() {
    let mut ui = support::Harness::new(State::multiple(items()), keyed_view, keyed_update);
    ui.focus_next();
    assert!(!ui.tap(named(Named::End)));
    assert!(!ui.tap(named(Named::Home)));
    assert!(ui.state.selected().is_empty());
}

#[test]
fn tab_away_after_a_press_takes_the_keys_too() {
    let mut ui = support::Harness::new(single(), keyed_view, keyed_update);
    ui.click(FIRST_ITEM);
    ui.focus_next();
    ui.focus_next();
    ui.tap(named(Named::ArrowRight));
    assert_eq!(ui.state.selected_one(), Some(Format::Bold));
}

#[test]
fn a_changed_keymap_is_used() {
    fn view(state: &State<Format>) -> Element<'_, Keyed> {
        let keymap = toggle_group::default_keymap()
            .unbind(&Chord::named(Named::ArrowRight))
            .bind(Chord::character('l'), Action::Next);
        toggle_group(state)
            .keymap(keymap)
            .on_event(Keyed::Group)
            .into()
    }
    let mut ui = support::Harness::new(single(), view, keyed_update);
    ui.focus_next();
    assert!(!ui.tap(named(Named::ArrowRight)));
    ui.tap(support::letter('l'));
    assert_eq!(ui.state.selected_one(), Some(Format::Italic));
}

#[test]
fn a_multiple_choice_group_takes_no_arrow_keys() {
    let mut ui = support::Harness::new(State::multiple(items()), keyed_view, keyed_update);
    ui.click(FIRST_ITEM);
    assert_eq!(ui.state.selected(), [Format::Bold]);
    assert!(!ui.tap(named(Named::ArrowRight)));
    assert_eq!(ui.state.selected(), [Format::Bold]);
}

#[test]
fn tab_reaches_each_enabled_item_of_a_multiple_choice_group() {
    let mut ui = support::Harness::new(State::multiple(items()), keyed_view, keyed_update);
    ui.focus_next();
    assert!(ui.tap(named(Named::Space)));
    assert_eq!(ui.state.selected(), [Format::Bold]);
    ui.focus_next();
    assert!(ui.tap(named(Named::Enter)));
    assert_eq!(ui.state.selected(), [Format::Bold, Format::Italic]);
    // The disabled item is skipped, so Tab goes on to the text input.
    ui.focus_next();
    ui.type_text("x");
    assert_eq!(ui.state.selected(), [Format::Bold, Format::Italic]);
}

#[test]
fn a_group_without_a_handler_takes_no_keys() {
    fn view(state: &State<Format>) -> Element<'_, Keyed> {
        toggle_group(state).into()
    }
    let mut ui = support::Harness::new(single(), view, keyed_update);
    ui.focus_next();
    ui.click(FIRST_ITEM);
    assert!(!ui.tap(named(Named::ArrowRight)));
    assert_eq!(ui.state.selected_one(), Some(Format::Bold));
}

/// Presses `key` as an app with an app-wide chord sees it: a press no
/// widget captured is what `keys::subscription()` delivers, and goes to
/// `State::key_event`.
fn app_press(ui: &mut support::Harness<State<Format>, Keyed>, keymap: &Keymap<Action>, key: Key) {
    let modifiers = Modifiers::CTRL;
    if ui.press(modifiers, key.clone()) {
        return;
    }
    let key = iced_cube::keys::Event { key, modifiers };
    if let Some(event) = ui.state.key_event(keymap, &key) {
        let _ = ui.state.update(event);
    }
}

#[test]
fn an_app_wide_keymap_moves_the_selection_once_wherever_focus_is() {
    let keymap = Keymap::new().bind(Chord::character(']').ctrl(), Action::Next);
    let mut ui = support::Harness::new(single(), keyed_view, keyed_update);
    app_press(&mut ui, &keymap, support::letter(']'));
    assert_eq!(
        ui.state.selected_one(),
        Some(Format::Italic),
        "nothing focused"
    );

    ui.click(FIRST_ITEM);
    assert_eq!(ui.state.selected_one(), Some(Format::Bold));
    app_press(&mut ui, &keymap, support::letter(']'));
    assert_eq!(
        ui.state.selected_one(),
        Some(Format::Italic),
        "group pressed"
    );
    ui.focus_next();
    ui.focus_next();
    app_press(&mut ui, &keymap, support::letter(']'));
    assert_eq!(
        ui.state.selected_one(),
        Some(Format::Bold),
        "text input focused"
    );
}

#[cfg(feature = "icedwright")]
#[path = "support/semantic.rs"]
mod semantic;

#[cfg(feature = "icedwright")]
#[test]
fn a_group_reports_each_item_as_a_toggle_button() {
    let mut state = State::multiple(items());
    let _ = state.update(Event::Toggle(Format::Bold));
    assert_eq!(
        semantic::yaml(view(&state, Variant::Outline)),
        r#"- group:
  - togglebutton "Bold" [disabled=false] [pressed] [focused=false] [focusable]:
    - text: Bold
  - togglebutton "Italic" [disabled=false] [pressed=false] [focused=false] [focusable]:
    - text: Italic
  - togglebutton "Underline" [disabled] [pressed=false]:
    - text: Underline
"#
    );
}

#[cfg(feature = "icedwright")]
#[test]
fn a_single_choice_group_reports_its_focus() {
    let state = single();
    let yaml = semantic::yaml(view(&state, Variant::Outline));
    assert!(
        yaml.starts_with("- group [focused=false] [focusable]:\n"),
        "{yaml}"
    );
}
