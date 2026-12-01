//! Links and buttons inside components take keyboard focus as the library's
//! own buttons do: Tab reaches each enabled one in turn, and Enter or Space
//! presses it.
#![cfg(all(
    feature = "bottom-nav",
    feature = "breadcrumb",
    feature = "chip",
    feature = "fab",
    feature = "pagination",
    feature = "status-bar"
))]

use iced::Element;
use iced::keyboard::Key;
use iced::keyboard::key::Named;
use iced_cube::feedback::chip::chip;
use iced_cube::navigation::pagination::{self, pagination};
use iced_cube::status_bar::{self, action, status_bar};
use iced_cube::{bottom_nav, breadcrumb, crumb, fab, lucide};

mod support;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Message {
    Crumb(usize),
    Page(pagination::Event),
    Remove,
    New,
    Go(usize),
    Status(&'static str),
}

/// A component's state and every message it sent.
struct World<T> {
    state: T,
    sent: Vec<Message>,
}

fn record<T>(world: &mut World<T>, message: Message) {
    world.sent.push(message);
}

/// Moves focus `stops` times, as Tab does, presses `key` and returns what
/// was sent.
fn sent_after<T>(
    state: T,
    view: for<'a> fn(&'a World<T>) -> Element<'a, Message>,
    stops: usize,
    key: Named,
) -> Vec<Message> {
    let world = World {
        state,
        sent: Vec::new(),
    };
    let mut ui = support::Harness::new(world, view, record::<T>);
    for _ in 0..stops {
        ui.focus_next();
    }
    assert!(ui.tap(Key::Named(key)), "the focused control takes {key:?}");
    ui.state.sent
}

#[test]
fn breadcrumb_links_are_tab_stops() {
    fn view(_: &World<()>) -> Element<'_, Message> {
        breadcrumb([
            crumb("Home").on_press(Message::Crumb(0)),
            crumb("Docs").on_press(Message::Crumb(1)),
            crumb("Pricing"),
        ])
        .into()
    }
    assert_eq!(sent_after((), view, 2, Named::Enter), [Message::Crumb(1)]);
}

#[test]
fn pagination_buttons_are_tab_stops_and_disabled_ones_are_skipped() {
    fn view(world: &World<pagination::State>) -> Element<'_, Message> {
        pagination(&world.state).on_event(Message::Page).into()
    }
    // Previous is disabled on the first page, so the second stop is page 2.
    let state = pagination::State::new(3).with_page(1);
    assert_eq!(
        sent_after(state, view, 2, Named::Space),
        [Message::Page(pagination::Event::Select(2))]
    );
}

#[test]
fn a_chip_x_is_a_tab_stop() {
    fn view(_: &World<()>) -> Element<'_, Message> {
        chip("Rust").on_remove(Message::Remove).into()
    }
    assert_eq!(sent_after((), view, 1, Named::Enter), [Message::Remove]);
}

#[test]
fn a_fab_is_a_tab_stop() {
    fn view(_: &World<()>) -> Element<'_, Message> {
        fab(lucide!(Plus))
            .label("New")
            .on_press(Message::New)
            .into()
    }
    assert_eq!(sent_after((), view, 1, Named::Space), [Message::New]);
}

#[test]
fn bottom_nav_destinations_are_tab_stops() {
    fn view(_: &World<()>) -> Element<'_, Message> {
        bottom_nav(0)
            .item(0, lucide!(House), "Home")
            .item(1, lucide!(Search), "Search")
            .on_select(Message::Go)
            .into()
    }
    assert_eq!(sent_after((), view, 2, Named::Enter), [Message::Go(1)]);
}

#[test]
fn status_bar_actions_are_tab_stops() {
    fn view<'a>(world: &'a World<status_bar::State<&'static str>>) -> Element<'a, Message> {
        status_bar(&world.state)
            .on_event(|event| match event {
                status_bar::Event::Press(id) => Message::Status(id),
                _ => Message::Status(""),
            })
            .into()
    }
    let state = status_bar::State::new().with_items([action("problems", "2 problems")]);
    assert_eq!(
        sent_after(state, view, 1, Named::Enter),
        [Message::Status("problems")]
    );
}
