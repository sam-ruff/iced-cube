#![cfg(feature = "data-table")]

use std::time::{Duration, Instant};

use iced::keyboard::{Key, Modifiers, key::Named};
use iced::widget::container;
use iced::{Element, Length, Point, Size, keyboard, mouse, touch, window};
use iced_cube::data::data_table::{Align, Column, Event, Output, State, column as col, data_table};
use iced_cube::overlay::{context_menu, dropdown_menu};
use iced_test::simulator::{self, Simulator};

#[derive(Debug, Clone)]
enum Message {
    Table(Event<u32>),
    Menu(context_menu::Event<u8, u32>),
}

#[derive(Debug, Clone)]
struct Payment {
    id: u32,
    email: String,
    status: &'static str,
    amount: f64,
}

fn columns() -> Vec<Column<Payment>> {
    vec![
        col("email", "Email", |p: &Payment| p.email.clone().into()).width(Length::FillPortion(3)),
        col("status", "Status", |p: &Payment| p.status.into()).filterable(true),
        col("amount", "Amount", |p: &Payment| p.amount.into())
            .align(Align::End)
            .format(|p| format!("${:.2}", p.amount)),
    ]
}

fn payments(count: u32) -> Vec<Payment> {
    (1..=count)
        .map(|id| Payment {
            id,
            email: format!("user{id}@example.com"),
            status: ["Paid", "Pending", "Failed"][(id % 3) as usize],
            amount: f64::from(id) * 10.0,
        })
        .collect()
}

fn state(count: u32) -> State<Payment, u32> {
    State::new(columns(), payments(count), |p| p.id)
}

fn view(state: &State<Payment, u32>) -> Element<'_, Message> {
    data_table(state).on_event(Message::Table).into()
}

fn desktop<'a>(element: Element<'a, Message>) -> Simulator<'a, Message> {
    Simulator::with_size(iced::Settings::default(), Size::new(800.0, 700.0), element)
}

fn events(ui: Simulator<'_, Message>) -> Vec<Event<u32>> {
    ui.into_messages()
        .filter_map(|message| match message {
            Message::Table(event) => Some(event),
            Message::Menu(_) => None,
        })
        .collect()
}

fn apply(events: Vec<Event<u32>>, state: &mut State<Payment, u32>) -> Vec<Output<u32>> {
    events
        .into_iter()
        .filter_map(|event| state.update(event))
        .collect()
}

fn press_key(key: Key, modifiers: Modifiers) -> iced::Event {
    iced::Event::Keyboard(keyboard::Event::KeyPressed {
        key: key.clone(),
        modified_key: key,
        physical_key: keyboard::key::Physical::Unidentified(
            keyboard::key::NativeCode::Unidentified,
        ),
        location: keyboard::Location::Standard,
        modifiers,
        text: None,
        repeat: false,
    })
}

fn click_at(ui: &mut Simulator<'_, Message>, position: Point) {
    ui.point_at(position);
    let _ = ui.simulate(simulator::click());
}

#[test]
fn renders_the_page_the_footer_and_the_toolbar() {
    let state = state(23);
    let mut ui = desktop(view(&state));
    for text in [
        "Email",
        "Amount",
        "user1@example.com",
        "user10@example.com",
        "$100.00",
        "Showing 1-10 of 23",
        "Page 1 of 3",
        "Rows per page",
        "Columns",
        "Status: All",
    ] {
        assert!(ui.find(text).is_ok(), "{text}");
    }
    assert!(
        ui.find("user11@example.com").is_err(),
        "only the page is built"
    );
}

#[test]
fn amounts_line_up_on_the_right() {
    let state = state(3);
    let mut ui = desktop(view(&state));
    let header = ui.find("Amount").expect("header").bounds();
    let short = ui.find("$10.00").expect("cell").bounds();
    let long = ui.find("$30.00").expect("cell").bounds();
    assert_eq!(short.x + short.width, long.x + long.width);
    assert!(
        header.x > short.x - 40.0,
        "the header sits at the right too"
    );
}

#[test]
fn clicking_a_header_sorts_by_it() {
    let mut state = state(5);
    let mut ui = desktop(view(&state));
    ui.click("Amount").expect("header");
    let emitted = events(ui);
    assert!(emitted.contains(&Event::Sort("amount")), "{emitted:?}");
    let _ = apply(emitted, &mut state);
    let _ = state.update(Event::Sort("amount"));
    let mut ui = desktop(view(&state));
    let top = ui.find("$50.00").expect("largest").bounds();
    let bottom = ui.find("$10.00").expect("smallest").bounds();
    assert!(top.y < bottom.y, "descending puts the largest first");
}

#[test]
fn typing_in_the_search_box_searches() {
    let state = state(5);
    let mut ui = desktop(view(&state));
    ui.click("Search...").expect("search box");
    let _ = ui.typewrite("u3");
    let emitted = events(ui);
    assert_eq!(
        emitted.last(),
        Some(&Event::Search("u3".into())),
        "{emitted:?}"
    );
}

#[test]
fn a_column_filter_offers_its_values() {
    let state = state(6);
    let mut ui = desktop(view(&state));
    ui.click("Status: All").expect("filter");
    ui.click("Status: Paid").expect("option in the open list");
    let emitted = events(ui);
    assert!(
        emitted.contains(&Event::Filter("status", Some("Paid".into()))),
        "{emitted:?}"
    );
}

#[test]
fn the_columns_menu_hides_a_column() {
    let mut state = state(3);
    let mut ui = desktop(view(&state));
    ui.click("Columns").expect("trigger");
    let emitted = events(ui);
    let _ = apply(emitted, &mut state);
    assert!(state.columns_menu().is_open());

    let mut ui = desktop(view(&state));
    let items: Vec<_> = ["Email", "Status", "Amount"]
        .iter()
        .filter(|label| ui.find(**label).is_ok())
        .collect();
    assert_eq!(items.len(), 3);
    let _ = ui.tap_key(Named::ArrowDown);
    let _ = ui.tap_key(Named::Enter);
    let emitted = events(ui);
    let _ = apply(emitted, &mut state);
    assert!(state.is_hidden("email"));
    let mut ui = desktop(view(&state));
    assert!(ui.find("user1@example.com").is_err());
}

#[test]
fn row_checkboxes_and_the_header_checkbox_select() {
    let mut state = state(12).with_selection(true);
    let mut ui = desktop(view(&state));
    let email = ui.find("user2@example.com").expect("row").bounds();
    // The checkbox column is 40 pixels wide, before the first cell's padding.
    click_at(&mut ui, Point::new(email.x - 8.0 - 20.0, email.center_y()));
    let header = ui.find("Email").expect("header").bounds();
    click_at(
        &mut ui,
        Point::new(header.x - 8.0 - 20.0, header.center_y()),
    );
    let emitted = events(ui);
    assert!(emitted.contains(&Event::Select(2, true)), "{emitted:?}");
    assert!(emitted.contains(&Event::SelectPage(true)), "{emitted:?}");
    let outputs = apply(emitted, &mut state);
    assert!(matches!(outputs.last(), Some(Output::Selected(keys)) if keys.len() == 10));
    let mut ui = desktop(view(&state));
    assert!(ui.find("Showing 1-10 of 12, 10 selected").is_ok());
}

#[test]
fn the_pager_turns_pages() {
    let mut state = state(23);
    let mut ui = desktop(view(&state));
    let page = ui.find("Page 1 of 3").expect("pager").bounds();
    // The next button is the last thing on the footer row.
    click_at(
        &mut ui,
        Point::new(
            page.x + page.width + 8.0 + 32.0 + 8.0 + 16.0,
            page.center_y(),
        ),
    );
    let emitted = events(ui);
    assert!(emitted.contains(&Event::NextPage), "{emitted:?}");
    let _ = apply(emitted, &mut state);
    let mut ui = desktop(view(&state));
    assert!(ui.find("Showing 11-20 of 23").is_ok());
    assert!(ui.find("user11@example.com").is_ok());
}

#[test]
fn keys_are_ignored_until_the_table_has_focus() {
    let state = state(5).with_selection(true);
    let mut ui = desktop(view(&state));
    let _ = ui.tap_key(Named::ArrowDown);
    assert!(events(ui).is_empty());

    let mut ui = desktop(view(&state));
    ui.click("user2@example.com").expect("row");
    let _ = ui.tap_key(Named::ArrowDown);
    let emitted = events(ui);
    assert!(
        matches!(emitted.first(), Some(Event::Focus(true))),
        "{emitted:?}"
    );
    assert!(emitted.contains(&Event::Press(2)));
    assert_eq!(emitted.last(), Some(&Event::Next));
}

#[test]
fn keyboard_selection_runs_end_to_end() {
    let mut state = state(12).with_selection(true);
    let steps: [(Key, Modifiers); 4] = [
        (Key::Named(Named::ArrowDown), Modifiers::empty()),
        (Key::Named(Named::Space), Modifiers::empty()),
        (Key::Character("a".into()), Modifiers::COMMAND),
        (Key::Named(Named::PageDown), Modifiers::empty()),
    ];
    let mut ui = desktop(view(&state));
    ui.click("user1@example.com").expect("row");
    let _ = apply(events(ui), &mut state);
    for (key, modifiers) in steps {
        // A fresh simulator starts unfocused, so click the highlighted row.
        let highlighted = state.highlighted().copied().expect("a highlighted row");
        let mut ui = desktop(view(&state));
        ui.click(format!("user{highlighted}@example.com").as_str())
            .expect("highlighted row");
        let _ = ui.simulate([press_key(key, modifiers)]);
        let _ = apply(events(ui), &mut state);
    }
    assert_eq!(state.selected().len(), 10, "Ctrl+A selected the page");
    assert_eq!(state.page(), 1);
    assert_eq!(state.highlighted(), Some(&11));
}

#[test]
fn enter_and_double_clicks_activate() {
    let mut state = state(3);
    let mut ui = desktop(view(&state));
    ui.click("user3@example.com").expect("row");
    ui.click("user3@example.com").expect("row");
    let _ = ui.tap_key(Named::Enter);
    let outputs = apply(events(ui), &mut state);
    assert!(outputs.contains(&Output::Activated(3)), "{outputs:?}");
}

#[test]
fn row_menus_open_by_right_click_button_and_keyboard() {
    let mut table = state(3);
    let _ = table.update(Event::Press(2));
    let menu = context_menu::State::<u8, u32>::new([dropdown_menu::item(1, "Refund")]);
    let element: Element<'_, Message> = data_table(&table)
        .context_menu(&menu, Message::Menu)
        .row_actions(true)
        .on_event(Message::Table)
        .into();
    let mut ui = desktop(element);
    let row = ui.find("user3@example.com").expect("row").bounds();
    ui.point_at(row.center());
    let _ = ui.simulate([
        iced::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)),
        iced::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Right)),
    ]);
    // The row actions button sits at the right end of the row.
    let amount = ui.find("$10.00").expect("first row").bounds();
    click_at(
        &mut ui,
        Point::new(amount.x + amount.width + 8.0 + 22.0, amount.center_y()),
    );
    ui.click("user2@example.com").expect("row");
    let _ = ui.simulate([press_key(Key::Named(Named::F10), Modifiers::SHIFT)]);

    let opened: Vec<_> = ui
        .into_messages()
        .filter_map(|message| match message {
            Message::Menu(context_menu::Event::Open(key, _)) => Some(("pointer", key)),
            Message::Menu(context_menu::Event::OpenFromKeyboard(key)) => Some(("keyboard", key)),
            _ => None,
        })
        .collect();
    assert_eq!(opened, [("pointer", 3), ("keyboard", 1), ("keyboard", 2)]);
}

#[test]
fn empty_and_loading_states_replace_the_rows() {
    let mut empty = state(3);
    let _ = empty.update(Event::Search("nothing".into()));
    let mut ui = desktop(
        data_table(&empty)
            .empty("No payments.")
            .on_event(Message::Table)
            .into(),
    );
    assert!(ui.find("No payments.").is_ok());
    ui.click("Clear filters").expect("button");
    assert!(events(ui).contains(&Event::ClearFilters));

    let loading = state(3);
    let mut ui = desktop(
        data_table(&loading)
            .loading(true)
            .on_event(Message::Table)
            .into(),
    );
    assert!(ui.find("Email").is_ok(), "the header stays");
    assert!(ui.find("user1@example.com").is_err(), "rows are replaced");
}

#[test]
fn a_narrow_table_becomes_cards_that_fit() {
    let state = state(4).with_selection(true);
    let element: Element<'_, Message> = container(view(&state)).width(328).into();
    let mut ui = Simulator::with_size(iced::Settings::default(), Size::new(360.0, 1400.0), element);
    assert!(
        ui.find("Select all").is_ok(),
        "cards have their own select-all"
    );
    for text in [
        "user1@example.com",
        "$40.00",
        "Showing 1-4 of 4, 0 selected",
        "Columns",
    ] {
        let bounds = ui.find(text).expect(text).bounds();
        assert!(
            bounds.x >= 0.0 && bounds.x + bounds.width <= 328.0,
            "{text}: {bounds:?}"
        );
        assert!(bounds.height <= 20.0, "{text} is on one line: {bounds:?}");
    }
    let first = ui.find("user1@example.com").expect("card").bounds();
    let label = ui.find("Amount").expect("labelled line").bounds();
    assert!(
        label.y > first.y,
        "each column is a line below the card's title"
    );
}

#[test]
fn pressing_and_holding_any_card_opens_its_menu() {
    let table = state(4);
    let menu = context_menu::State::<u8, u32>::new([dropdown_menu::item(1, "Refund")]);
    for id in 1..=4 {
        let element: Element<'_, Message> = container(
            data_table(&table)
                .context_menu(&menu, Message::Menu)
                .row_actions(true)
                .on_event(Message::Table),
        )
        .width(328)
        .into();
        let mut ui =
            Simulator::with_size(iced::Settings::default(), Size::new(360.0, 1400.0), element);
        let card = ui
            .find(format!("user{id}@example.com"))
            .expect("card")
            .bounds();
        let position = Point::new(card.x + 20.0, card.y + 40.0);
        ui.point_at(position);
        let finger = touch::Finger(1);
        let start = Instant::now();
        let _ = ui.simulate([
            iced::Event::Touch(touch::Event::FingerPressed {
                id: finger,
                position,
            }),
            iced::Event::Window(window::Event::RedrawRequested(start)),
            iced::Event::Window(window::Event::RedrawRequested(
                start + Duration::from_millis(600),
            )),
            iced::Event::Touch(touch::Event::FingerLifted {
                id: finger,
                position,
            }),
        ]);
        let opened: Vec<_> = ui
            .into_messages()
            .filter_map(|message| match message {
                Message::Menu(context_menu::Event::Open(key, _)) => Some(key),
                _ => None,
            })
            .collect();
        assert_eq!(opened, [id], "card {id}");
    }
}

#[test]
fn a_thousand_rows_only_build_the_page() {
    let started = Instant::now();
    let mut state = state(1000).with_page_sizes([100]);
    let _ = state.update(Event::Sort("amount"));
    let _ = state.update(Event::Sort("amount"));
    let _ = state.update(Event::Search("user".into()));
    let element: Element<'_, Message> = data_table(&state)
        .height(400)
        .on_event(Message::Table)
        .into();
    let mut ui = desktop(element);
    assert!(ui.find("user1000@example.com").is_ok(), "sorted descending");
    assert!(
        ui.find("user960@example.com").is_err(),
        "rows below the view are not built"
    );
    assert!(ui.find("Showing 1-100 of 1000").is_ok());
    let _ = ui.simulate([iced::Event::Mouse(mouse::Event::WheelScrolled {
        delta: mouse::ScrollDelta::Pixels { x: 0.0, y: -2000.0 },
    })]);
    let elapsed = started.elapsed();
    assert!(elapsed < Duration::from_secs(5), "took {elapsed:?}");
}

#[test]
fn a_filling_table_keeps_its_footer_in_view() {
    let state = state(60).with_page_sizes([50]);
    let element: Element<'_, Message> = data_table(&state)
        .height(Length::Fill)
        .on_event(Message::Table)
        .into();
    let mut ui = desktop(element);
    let pager = ui.find("Page 1 of 2").expect("pager").bounds();
    assert!(pager.height > 0.0, "{pager:?}");
    assert!(pager.y + pager.height <= 700.0, "{pager:?}");
    assert!(
        ui.find("user50@example.com").is_err(),
        "rows below the view are not built"
    );
}

/// A point on the right edge of a column's header cell. The columns share
/// 800 pixels as 480, 160 and 160 until one is dragged.
fn edge(header: iced::Rectangle, x: f32) -> Point {
    Point::new(x, header.center_y())
}

/// What the table sent, apart from taking focus.
fn changes(ui: Simulator<'_, Message>) -> Vec<Event<u32>> {
    events(ui)
        .into_iter()
        .filter(|event| !matches!(event, Event::Focus(_)))
        .collect()
}

fn drag(ui: &mut Simulator<'_, Message>, from: Point, to: Point) {
    ui.point_at(from);
    let _ = ui.simulate([iced::Event::Mouse(mouse::Event::ButtonPressed(
        mouse::Button::Left,
    ))]);
    ui.point_at(to);
    let _ = ui.simulate([
        iced::Event::Mouse(mouse::Event::CursorMoved { position: to }),
        iced::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
    ]);
}

#[test]
fn dragging_a_header_edge_resizes_its_column() {
    let mut state = state(3);
    let mut ui = desktop(view(&state));
    let before = ui.find("Status").expect("header").bounds();
    let from = edge(ui.find("Email").expect("header").bounds(), 480.0);
    drag(&mut ui, from, Point::new(400.0, from.y));
    let emitted = changes(ui);
    assert_eq!(
        emitted,
        [Event::Resize(vec![("email", 400.0)])],
        "the drag resizes and does not sort"
    );
    let _ = apply(emitted, &mut state);

    let mut ui = desktop(view(&state));
    let after = ui.find("Status").expect("header").bounds();
    assert_eq!(before.x - after.x, 80.0, "the next column follows the edge");
    let amount = ui.find("$10.00").expect("cell").bounds();
    assert!(
        amount.x + amount.width <= 800.0,
        "the other columns still fill the table"
    );
}

#[test]
fn a_drag_holds_the_columns_before_it_still() {
    let state = state(3);
    let mut ui = desktop(view(&state));
    let from = edge(ui.find("Status").expect("header").bounds(), 640.0);
    drag(&mut ui, from, Point::new(700.0, from.y));
    assert_eq!(
        changes(ui),
        [Event::Resize(vec![("email", 480.0), ("status", 220.0)])]
    );
}

#[test]
fn a_column_cannot_be_dragged_past_what_the_others_can_give() {
    let state = state(3);
    let mut ui = desktop(view(&state));
    let from = edge(ui.find("Email").expect("header").bounds(), 480.0);
    drag(&mut ui, from, Point::new(790.0, from.y));
    // The two columns after it keep 40 pixels each.
    assert_eq!(changes(ui), [Event::Resize(vec![("email", 720.0)])]);

    let mut ui = desktop(view(&state));
    drag(&mut ui, from, Point::new(10.0, from.y));
    assert_eq!(changes(ui), [Event::Resize(vec![("email", 40.0)])]);
}

#[test]
fn a_column_grows_into_room_no_column_uses() {
    let state = state(3)
        .with_width("email", 200.0)
        .with_width("status", 100.0)
        .with_width("amount", 100.0);
    let mut ui = desktop(view(&state));
    let from = edge(ui.find("Amount").expect("header").bounds(), 400.0);
    drag(&mut ui, from, Point::new(450.0, from.y));
    assert_eq!(
        changes(ui),
        [Event::Resize(vec![
            ("email", 200.0),
            ("status", 100.0),
            ("amount", 150.0)
        ])]
    );
}

#[test]
fn an_unsteady_press_on_an_edge_resizes_nothing() {
    let state = state(3);
    let mut ui = desktop(view(&state));
    let from = edge(ui.find("Email").expect("header").bounds(), 480.0);
    drag(&mut ui, from, Point::new(481.0, from.y));
    assert_eq!(changes(ui), []);
}

#[test]
fn a_double_click_on_a_header_edge_resets_the_width() {
    let mut state = state(3).with_width("email", 300.0);
    let mut ui = desktop(view(&state));
    let at = edge(ui.find("Email").expect("header").bounds(), 300.0);
    click_at(&mut ui, at);
    click_at(&mut ui, at);
    let emitted = changes(ui);
    assert_eq!(emitted, [Event::ResetWidth("email")]);
    let _ = apply(emitted, &mut state);
    assert_eq!(state.width("email"), None);
}

#[test]
fn a_column_that_is_not_resizable_has_no_edge_to_drag() {
    let columns = columns().into_iter().map(|column| column.resizable(false));
    let state = State::new(columns, payments(3), |p| p.id);
    let mut ui = desktop(view(&state));
    let from = edge(ui.find("Email").expect("header").bounds(), 480.0);
    drag(&mut ui, from, Point::new(400.0, from.y));
    assert!(
        events(ui)
            .iter()
            .all(|event| !matches!(event, Event::Resize(_))),
    );
}

#[test]
fn a_disabled_table_does_not_resize() {
    let state = state(3);
    let element: Element<'_, Message> = data_table(&state).into();
    let mut ui = desktop(element);
    let from = edge(ui.find("Email").expect("header").bounds(), 480.0);
    drag(&mut ui, from, Point::new(400.0, from.y));
    assert_eq!(events(ui), []);
}

mod support;

#[test]
fn tab_reaches_the_header_before_the_rows() {
    fn view(state: &State<Payment, u32>) -> Element<'_, Message> {
        data_table(state)
            .toolbar(false)
            .on_event(Message::Table)
            .into()
    }
    fn update(state: &mut State<Payment, u32>, message: Message) {
        if let Message::Table(event) = message {
            let _ = state.update(event);
        }
    }
    let mut ui = support::Harness::new(state(3).with_selection(true), view, update);
    // The table's own keyboard focus comes first, then what it holds.
    ui.focus_next();
    ui.focus_next();
    assert!(ui.tap(Key::Named(Named::Space)));
    assert_eq!(
        ui.state.selected().len(),
        3,
        "the stop after the table is the header's select-all box"
    );
}

#[cfg(feature = "icedwright")]
#[path = "support/semantic.rs"]
mod semantic;

#[cfg(feature = "icedwright")]
#[test]
fn the_grid_reports_a_table_of_rows_and_cells() {
    let state = state(2).with_sort("amount", iced_cube::data::data_table::Direction::Descending);
    let element: Element<'_, Message> = data_table(&state)
        .toolbar(false)
        .on_event(Message::Table)
        .into();
    let tree = semantic::Recorder::default().tree(element);
    let Some(table) = tree
        .iter()
        .find(|node| node.role == icedwright_types::Role::Table)
    else {
        panic!("no table in the tree");
    };
    let yaml = icedwright_semantics::yaml::write(&tree, table.id, &Default::default());
    let expected = r#"- table:
  - row [prop:click-clock="probe"]:
    - columnheader "Email" [prop:sort="none"]:
      - text: Email
    - columnheader "Status" [prop:sort="none"]:
      - text: Status
    - columnheader "Amount" [prop:sort="descending"]:
      - text: Amount
  - row [disabled=false] [position=1] [set-size=2] [prop:click-clock="probe"]:
    - cell "user2@example.com":
      - text: user2@example.com
    - cell "Failed":
      - text: Failed
    - cell "$20.00":
      - text: $20.00
  - row [disabled=false] [position=2] [set-size=2] [prop:click-clock="probe"]:
    - cell "user1@example.com":
      - text: user1@example.com
    - cell "Pending":
      - text: Pending
    - cell "$10.00":
      - text: $10.00
"#;
    assert_eq!(yaml, expected);
}
