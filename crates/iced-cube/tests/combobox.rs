#![cfg(feature = "combobox")]

use futures::executor::block_on;
use iced::keyboard::key::Named;
use iced::{Element, Point, widget};
use iced_cube::forms::combobox::{Event, State, combobox};
use iced_cube::primitives::input::Size;
use iced_test::core::clipboard;
use iced_test::core::widget::operation::{focusable, text_input};
use iced_test::runtime::user_interface::{self, UserInterface};
use iced_test::simulator::{Simulator, click, simulator};

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Fruit(Event),
}

const FRUITS: [&str; 5] = ["Apple", "Banana", "Blueberry", "Cherry", "Grape"];

fn field_id() -> widget::Id {
    widget::Id::new("fruit")
}

fn view<'a>(state: &'a State<&'static str>) -> Element<'a, Message> {
    combobox(state)
        .placeholder("Search fruit...")
        .empty("No fruit found.")
        .id(field_id())
        .on_event(Message::Fruit)
        .into()
}

fn events(ui: Simulator<'_, Message>) -> Vec<Event> {
    ui.into_messages()
        .map(|Message::Fruit(event)| event)
        .collect()
}

fn apply(state: &mut State<&'static str>, events: Vec<Event>) -> Option<&'static str> {
    events
        .into_iter()
        .filter_map(|event| state.update(event))
        .last()
}

#[test]
fn clicking_the_field_opens_the_list() {
    let mut state = State::new(FRUITS);
    let mut ui = simulator(view(&state));
    assert!(ui.find("Banana").is_err());
    ui.click(field_id()).expect("field is rendered");

    let events = events(ui);
    assert_eq!(events, [Event::Open]);
    let _ = apply(&mut state, events);

    let mut ui = simulator(view(&state));
    for fruit in FRUITS {
        assert!(ui.find(fruit).is_ok(), "{fruit}");
    }
}

#[test]
fn typing_filters_the_list() {
    let mut state = State::new(FRUITS);
    let mut ui = simulator(view(&state));
    ui.click(field_id()).expect("field is rendered");
    let _ = ui.typewrite("b");

    let events = events(ui);
    assert_eq!(events, [Event::Open, Event::Input("b".into())]);
    let _ = apply(&mut state, events);

    let mut ui = simulator(view(&state));
    assert!(ui.find("Banana").is_ok());
    assert!(ui.find("Blueberry").is_ok());
    assert!(ui.find("Cherry").is_err());
}

#[test]
fn arrows_and_enter_choose_a_suggestion() {
    let mut state = State::new(FRUITS);
    let _ = state.update(Event::Open);

    let mut ui = simulator(view(&state));
    let _ = ui.tap_key(Named::ArrowDown);
    let _ = ui.tap_key(Named::ArrowDown);
    let _ = ui.tap_key(Named::Enter);

    let events = events(ui);
    assert_eq!(
        events,
        [Event::Next, Event::Next, Event::ActivateHighlighted]
    );
    assert_eq!(apply(&mut state, events), Some("Blueberry"));
    assert!(!state.is_open());

    let mut ui = simulator(view(&state));
    assert!(ui.find("Blueberry").is_ok());
    assert!(ui.find("Banana").is_err());
}

#[test]
fn escape_closes_the_list() {
    let mut state = State::new(FRUITS);
    let _ = state.update(Event::Input("an".into()));

    let mut ui = simulator(view(&state));
    let _ = ui.tap_key(Named::Escape);

    let events = events(ui);
    assert_eq!(events, [Event::Close]);
    let _ = apply(&mut state, events);
    assert!(!state.is_open());
    assert_eq!(state.query(), "");
}

#[test]
fn clicking_outside_closes_the_list() {
    let mut state = State::new(FRUITS);
    let _ = state.update(Event::Open);

    let mut ui = simulator(view(&state));
    ui.point_at(Point::new(600.0, 600.0));
    let _ = ui.simulate(click());

    assert_eq!(events(ui), [Event::Close]);
}

#[test]
fn clicking_outside_a_focused_field_closes_the_list_once() {
    let mut state = State::new(FRUITS);
    let _ = state.update(Event::Open);

    let mut ui = simulator(view(&state));
    ui.click(field_id()).expect("field is rendered");
    ui.point_at(Point::new(600.0, 600.0));
    let _ = ui.simulate(click());
    let position = Point::new(600.0, 600.0);
    let _ = ui.simulate([iced::Event::Mouse(iced::mouse::Event::CursorMoved {
        position,
    })]);

    assert_eq!(events(ui), [Event::Close]);
}

#[test]
fn the_list_matches_the_field_width_and_opens_below_it() {
    let mut state = State::new(FRUITS);
    let _ = state.update(Event::Open);
    let element: Element<'_, Message> = combobox(&state)
        .id(field_id())
        .width(300)
        .on_event(Message::Fruit)
        .into();
    let mut ui = simulator(element);
    let field = ui.find(field_id()).expect("field is rendered").bounds();
    let apple = ui.find("Apple").expect("list is open").bounds();
    assert!(apple.y > field.y + field.height);
    assert!(apple.x > field.x && apple.x < field.x + 30.0);
}

#[test]
fn sizes_follow_the_input_sizes() {
    let state = State::new(FRUITS);
    let heights: Vec<f32> = Size::ALL
        .iter()
        .map(|&size| {
            let element: Element<'_, Message> = combobox(&state)
                .id(field_id())
                .size(size)
                .on_event(Message::Fruit)
                .into();
            simulator(element)
                .find(field_id())
                .expect("field is rendered")
                .bounds()
                .height
        })
        .collect();
    let expected: Vec<f32> = Size::ALL.iter().map(|size| size.metrics().height).collect();
    assert_eq!(heights, expected);
}

#[test]
fn clicking_a_suggestion_chooses_it() {
    let mut state = State::new(FRUITS);
    let _ = state.update(Event::Open);

    let mut ui = simulator(view(&state));
    ui.click("Cherry").expect("suggestion is rendered");

    let events = events(ui);
    assert!(events.contains(&Event::Activate(3)), "{events:?}");
    assert_eq!(apply(&mut state, events), Some("Cherry"));
}

#[test]
fn a_query_with_no_match_shows_the_empty_message() {
    let mut state = State::new(FRUITS);
    let _ = state.update(Event::Input("kiwi".into()));

    let mut ui = simulator(view(&state));
    assert!(ui.find("No fruit found.").is_ok());
    assert!(ui.find("Apple").is_err());
}

#[test]
fn keys_pass_through_while_closed_and_unfocused() {
    let state = State::new(FRUITS);
    let mut ui = simulator(view(&state));
    let _ = ui.tap_key(Named::ArrowDown);
    let _ = ui.tap_key(Named::Enter);
    assert!(events(ui).is_empty());
}

#[test]
fn disabled_combobox_ignores_input() {
    let state = State::new(FRUITS).with_selected(&"Grape");
    let element: Element<'_, Message> = combobox(&state).id(field_id()).into();
    let mut ui = simulator(element);
    ui.click(field_id()).expect("field is rendered");
    let _ = ui.typewrite("a");
    let _ = ui.tap_key(Named::ArrowDown);
    assert_eq!(ui.into_messages().count(), 0);
}

#[test]
fn invalid_combobox_renders_differently() -> Result<(), iced_test::Error> {
    let state = State::new(FRUITS);
    let path = std::env::temp_dir()
        .join(format!("iced-cube-combobox-{}", std::process::id()))
        .join("invalid");
    let matches = |invalid: bool| -> Result<bool, iced_test::Error> {
        let element: Element<'_, Message> = combobox(&state)
            .invalid(invalid)
            .on_event(Message::Fruit)
            .into();
        let mut ui = simulator(element);
        ui.snapshot(&iced_cube::theme::light())?.matches_hash(&path)
    };
    // The first render records its hash; the valid field must differ.
    assert!(matches(true)?);
    assert!(!matches(false)?);
    Ok(())
}

/// Builds the combobox of `state` on top of the widget state left by the
/// previous build, as the runtime does after every update.
fn rebuild<'a>(
    state: &'a State<&'static str>,
    cache: user_interface::Cache,
    renderer: &mut iced_test::renderer::Renderer,
) -> UserInterface<'a, Message, iced::Theme, iced_test::renderer::Renderer> {
    UserInterface::build(view(state), iced::Size::new(800.0, 600.0), cache, renderer)
}

#[test]
fn picking_moves_the_caret_to_the_end() {
    use iced_test::core::renderer::Headless;

    let Some(mut renderer) = block_on(<iced_test::renderer::Renderer as Headless>::new(
        iced::Font::with_name("Fira Sans"),
        iced::Pixels(16.0),
        Some("tiny-skia"),
    )) else {
        panic!("a headless renderer");
    };

    // "Blue" typed with the caret moved back after "Bl".
    let mut state = State::new(FRUITS);
    let _ = state.update(Event::Input("Blue".into()));
    let mut ui = rebuild(&state, user_interface::Cache::default(), &mut renderer);
    ui.operate(&renderer, &mut focusable::focus(field_id()));
    ui.operate(&renderer, &mut text_input::move_cursor_to(field_id(), 2));
    let cache = ui.into_cache();

    let _ = state.update(Event::ActivateHighlighted);
    assert_eq!(state.selected(), Some(&"Blueberry"));
    let mut ui = rebuild(&state, cache, &mut renderer);

    let mut messages = Vec::new();
    let events: Vec<iced::Event> = iced_test::simulator::typewrite("X").collect();
    let _ = ui.update(
        &events,
        iced::mouse::Cursor::Unavailable,
        &mut renderer,
        &mut clipboard::Null,
        &mut messages,
    );
    assert_eq!(
        messages,
        [Message::Fruit(Event::Input("BlueberryX".into()))],
        "typing after a pick continues from the end"
    );
}

#[cfg(feature = "icedwright")]
#[path = "support/semantic.rs"]
mod semantic;

#[cfg(feature = "icedwright")]
#[test]
fn a_combobox_reports_its_value_and_its_open_list() {
    let mut state = State::new(FRUITS).with_selected(&"Grape");
    assert_eq!(
        semantic::yaml(view(&state)),
        r#"- combobox "Search fruit..." [disabled=false] [expanded=false] [placeholder="Search fruit..."]:
  - /value: Grape
  - textbox [focused=false] [focusable]: Grape
"#
    );
    let _ = state.update(Event::Open);
    assert_eq!(
        semantic::yaml(view(&state)),
        r#"- combobox "Grape" [disabled=false] [expanded] [placeholder="Grape"]:
  - /value: ""
  - textbox [focused=false] [focusable]: Grape
  - listbox:
    - option "Apple" [disabled=false] [selected=false]:
      - text: Apple
    - option "Banana" [disabled=false] [selected=false]:
      - text: Banana
    - option "Blueberry" [disabled=false] [selected=false]:
      - text: Blueberry
    - option "Cherry" [disabled=false] [selected=false]:
      - text: Cherry
    - option "Grape" [disabled=false] [selected]:
      - text: Grape
"#
    );
}
