#![cfg(feature = "slider")]

use iced::{Element, Point, Settings, Size};
use iced_cube::primitives::slider;
use iced_cube::primitives::slider::HANDLE_RADIUS;
use iced_test::simulator::{Simulator, click};

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Volume(u8),
    Released,
}

const WIDTH: f32 = 400.0;

fn run(element: Element<'_, Message>, x: f32) -> Vec<Message> {
    let mut ui = Simulator::with_size(Settings::default(), Size::new(WIDTH, 100.0), element);
    ui.point_at(Point::new(x, HANDLE_RADIUS));
    ui.simulate(click());
    ui.into_messages().collect()
}

#[test]
fn clicking_the_track_emits_the_value_under_the_cursor() {
    let element = slider(0..=100, 10)
        .on_change(Message::Volume)
        .on_release(Message::Released)
        .into();

    let messages = run(element, WIDTH / 2.0);
    assert_eq!(messages, vec![Message::Volume(50), Message::Released]);
}

#[test]
fn step_snaps_the_emitted_value() {
    let element = slider(0..=100, 0)
        .step(25)
        .on_change(Message::Volume)
        .into();

    let messages = run(element, WIDTH * 0.4);
    assert_eq!(messages, vec![Message::Volume(50)]);
}

#[test]
fn disabled_slider_emits_nothing() {
    let element = slider(0..=100, 10).into();

    assert!(run(element, WIDTH / 2.0).is_empty());
}

#[test]
fn value_label_is_rendered() {
    let element: Element<'_, Message> = slider(0..=100, 42_u8)
        .label("Volume")
        .show_value()
        .on_change(Message::Volume)
        .into();
    let mut ui = Simulator::with_size(Settings::default(), Size::new(WIDTH, 100.0), element);

    assert!(ui.find("Volume").is_ok());
    assert!(ui.find("42").is_ok());
}

mod support;

use iced::keyboard::{Key, key::Named};
use iced_cube::Chord;
use iced_cube::primitives::slider::Action;

#[derive(Debug, Clone, PartialEq)]
enum Keyed {
    Volume(u8),
    Released,
    Typed,
}

#[derive(Debug, Default)]
struct Screen {
    volume: u8,
    released: usize,
}

/// A slider stepping by ten with a text input after it, so Tab has
/// somewhere to go.
fn keyed_view(screen: &Screen) -> Element<'_, Keyed> {
    iced::widget::column![
        iced::widget::container(
            slider(0..=100, screen.volume)
                .step(10)
                .on_change(Keyed::Volume)
                .on_release(Keyed::Released),
        )
        .width(WIDTH),
        iced::widget::text_input("", "").on_input(|_| Keyed::Typed),
    ]
    .into()
}

fn keyed_update(screen: &mut Screen, message: Keyed) {
    match message {
        Keyed::Volume(volume) => screen.volume = volume,
        Keyed::Released => screen.released += 1,
        Keyed::Typed => {}
    }
}

fn harness(volume: u8) -> support::Harness<Screen, Keyed> {
    let screen = Screen {
        volume,
        released: 0,
    };
    support::Harness::new(screen, keyed_view, keyed_update)
}

fn named(named: Named) -> Key {
    Key::Named(named)
}

#[test]
fn keys_act_only_after_the_slider_is_pressed() {
    let mut ui = harness(40);
    assert!(!ui.tap(named(Named::ArrowRight)), "not pressed yet");
    assert_eq!(ui.state.volume, 40);

    ui.click(Point::new(WIDTH / 2.0, HANDLE_RADIUS));
    assert_eq!(ui.state.volume, 50);
    assert!(ui.tap(named(Named::ArrowRight)));
    assert_eq!(ui.state.volume, 60);
    ui.tap(named(Named::End));
    assert_eq!(ui.state.volume, 100);

    // A press elsewhere hands the keys back to the rest of the app.
    ui.click(Point::new(WIDTH / 2.0, 150.0));
    assert!(!ui.tap(named(Named::Home)));
    assert_eq!(ui.state.volume, 100);
}

#[test]
fn tab_focus_gives_the_slider_its_keys_and_tab_away_takes_them() {
    let mut ui = harness(40);
    ui.focus_next();
    assert!(ui.tap(named(Named::ArrowLeft)));
    assert_eq!(ui.state.volume, 30);

    ui.focus_next();
    ui.tap(named(Named::ArrowLeft));
    assert_eq!(ui.state.volume, 30, "the text input has the keys now");
}

#[test]
fn tab_away_after_a_press_takes_the_keys_too() {
    let mut ui = harness(40);
    ui.click(Point::new(WIDTH / 2.0, HANDLE_RADIUS));
    ui.focus_next();
    ui.focus_next();
    ui.tap(named(Named::ArrowRight));
    assert_eq!(ui.state.volume, 50);
}

#[test]
fn hovering_alone_gives_no_keys() {
    let mut ui = harness(40);
    let over = iced::mouse::Cursor::Available(Point::new(WIDTH / 2.0, HANDLE_RADIUS));
    let captured = ui.batch_with(
        over,
        [support::press(
            iced::keyboard::Modifiers::empty(),
            named(Named::ArrowUp),
        )],
    );
    assert_eq!(captured, [false]);
    assert_eq!(ui.state.volume, 40);
}

#[test]
fn a_key_change_is_released_at_once() {
    let mut ui = harness(40);
    ui.focus_next();
    ui.tap(named(Named::ArrowRight));
    assert_eq!(ui.state.volume, 50);
    assert_eq!(ui.state.released, 1);

    // At the end of the range a key changes nothing and sends nothing.
    ui.tap(named(Named::Home));
    ui.tap(named(Named::Home));
    assert_eq!(ui.state.volume, 0);
    assert_eq!(ui.state.released, 2);
}

#[test]
fn a_changed_keymap_is_used() {
    fn view(volume: &u8) -> Element<'_, Message> {
        let keymap = slider::default_keymap()
            .unbind(&Chord::named(Named::ArrowRight))
            .bind(Chord::character('m'), Action::Min);
        iced::widget::container(
            slider(0..=100, *volume)
                .keymap(keymap)
                .on_change(Message::Volume),
        )
        .width(WIDTH)
        .into()
    }
    fn update(volume: &mut u8, message: Message) {
        if let Message::Volume(next) = message {
            *volume = next;
        }
    }
    let mut ui = support::Harness::new(40, view, update);
    ui.focus_next();
    assert!(!ui.tap(named(Named::ArrowRight)));
    assert_eq!(ui.state, 40);
    ui.tap(support::letter('m'));
    assert_eq!(ui.state, 0);
}

#[cfg(feature = "icedwright")]
#[path = "support/semantic.rs"]
mod semantic;

#[cfg(feature = "icedwright")]
#[test]
fn a_slider_reports_its_value_in_its_range() {
    let element: Element<'_, Message> = slider(0..=100, 42u8)
        .label("Volume")
        .on_change(Message::Volume)
        .into();
    assert_eq!(
        semantic::yaml(element),
        "- text: Volume\n- slider \"Volume\" [disabled=false] [focused=false] [focusable] [value=42] [min=0] [max=100]\n"
    );
}
