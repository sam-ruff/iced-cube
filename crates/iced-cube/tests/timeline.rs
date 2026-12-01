#![cfg(feature = "timeline")]

use std::time::Duration;

use iced::{Element, Event, Point, Settings, Size, mouse, touch};
use iced_cube::data::timeline::{
    self, Action, LABEL_WIDTH, PLAYHEAD_RADIUS, RULER_HEIGHT, Span, TRACK_HEIGHT, Timing, Tone,
    lane, track_bounds,
};
use iced_test::simulator::Simulator;

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Step(usize),
}

const WIDTH: f32 = 400.0;
const STEPS: [Tone; 5] = [
    Tone::Neutral,
    Tone::Success,
    Tone::Warning,
    Tone::Destructive,
    Tone::Neutral,
];

fn simulator(element: Element<'_, Message>) -> Simulator<'_, Message> {
    Simulator::with_size(Settings::default(), Size::new(WIDTH, 200.0), element)
}

/// The x of step `index` of five on a timeline with no lanes.
fn step_x(index: usize) -> f32 {
    PLAYHEAD_RADIUS + (WIDTH - PLAYHEAD_RADIUS * 2.0) * index as f32 / 4.0
}

fn moved(x: f32, y: f32) -> Event {
    Event::Mouse(mouse::Event::CursorMoved {
        position: Point::new(x, y),
    })
}

fn pressed() -> Event {
    Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
}

fn released() -> Event {
    Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
}

#[test]
fn pressing_the_track_selects_the_step_under_the_pointer() {
    let mut ui = simulator(timeline::timeline(STEPS, 0).on_select(Message::Step).into());
    let y = TRACK_HEIGHT / 2.0;
    ui.point_at(Point::new(step_x(3) + 3.0, y));
    ui.simulate([pressed(), released()]);
    assert_eq!(
        ui.into_messages().collect::<Vec<_>>(),
        vec![Message::Step(3)]
    );
}

#[test]
fn pressing_the_current_step_sends_nothing() {
    let mut ui = simulator(timeline::timeline(STEPS, 2).on_select(Message::Step).into());
    ui.point_at(Point::new(step_x(2), TRACK_HEIGHT / 2.0));
    ui.simulate([pressed(), released()]);
    assert!(ui.into_messages().next().is_none());
}

#[test]
fn dragging_sends_each_new_step_once() {
    let mut ui = simulator(timeline::timeline(STEPS, 0).on_select(Message::Step).into());
    let y = TRACK_HEIGHT / 2.0;
    ui.point_at(Point::new(step_x(1), y));
    ui.simulate([
        moved(step_x(1), y),
        pressed(),
        moved(step_x(1) + 4.0, y),
        moved(step_x(2), y),
        // Past the end, and far below the track, still follows the pointer.
        moved(WIDTH + 50.0, 180.0),
        released(),
        moved(step_x(0), y),
    ]);
    assert_eq!(
        ui.into_messages().collect::<Vec<_>>(),
        vec![Message::Step(1), Message::Step(2), Message::Step(4)]
    );
}

#[test]
fn a_finger_drags_the_playhead() {
    let mut ui = simulator(timeline::timeline(STEPS, 0).on_select(Message::Step).into());
    let y = TRACK_HEIGHT / 2.0;
    let finger = touch::Finger(1);
    ui.simulate([
        Event::Touch(touch::Event::FingerPressed {
            id: finger,
            position: Point::new(step_x(1), y),
        }),
        Event::Touch(touch::Event::FingerMoved {
            id: finger,
            position: Point::new(step_x(3), y),
        }),
        Event::Touch(touch::Event::FingerLifted {
            id: finger,
            position: Point::new(step_x(3), y),
        }),
    ]);
    assert_eq!(
        ui.into_messages().collect::<Vec<_>>(),
        vec![Message::Step(1), Message::Step(3)]
    );
}

#[test]
fn a_timeline_without_a_message_ignores_presses() {
    let mut ui = simulator(timeline::timeline(STEPS, 0).into());
    ui.point_at(Point::new(step_x(3), TRACK_HEIGHT / 2.0));
    ui.simulate([pressed(), released()]);
    assert!(ui.into_messages().next().is_none());
}

#[test]
fn lanes_move_the_track_right_of_their_labels_and_scrub_too() {
    let element = timeline::timeline(STEPS, 0)
        .lane(lane("Load", [Span::new(0, 2)]))
        .lane(lane("Save", [Span::new(3, 4).tone(Tone::Success)]))
        .on_select(Message::Step);
    let mut ui = simulator(element.into());
    let bounds = iced::Rectangle::new(Point::ORIGIN, Size::new(WIDTH, 100.0));
    let track = track_bounds(bounds, LABEL_WIDTH);
    // A press on the second lane row lands on the last step.
    ui.point_at(Point::new(track.x + track.width, TRACK_HEIGHT + 30.0));
    ui.simulate([pressed(), released()]);
    // Over the labels the pointer is left of the track, so it picks the first.
    ui.point_at(Point::new(10.0, TRACK_HEIGHT / 2.0));
    ui.simulate([pressed(), released()]);
    assert_eq!(
        ui.into_messages().collect::<Vec<_>>(),
        vec![Message::Step(4)]
    );
}

#[test]
fn keyboard_actions_follow_the_default_keymap() {
    let keymap = timeline::default_keymap();
    let mut current = 0;
    for (key, expected) in [
        (iced::keyboard::key::Named::ArrowRight, 1),
        (iced::keyboard::key::Named::End, 4),
        (iced::keyboard::key::Named::ArrowLeft, 3),
        (iced::keyboard::key::Named::Home, 0),
    ] {
        let Some(action) = keymap.resolve(
            &iced::keyboard::Key::Named(key),
            iced::keyboard::Modifiers::empty(),
        ) else {
            panic!("{key:?} is bound");
        };
        current = action.apply(current, STEPS.len());
        assert_eq!(current, expected, "{key:?}");
    }
    assert_eq!(Action::PageForward.apply(0, STEPS.len()), 4);
}

#[test]
fn a_narrow_timeline_keeps_its_height_and_still_scrubs() {
    let element: Element<'_, Message> = iced::widget::container(
        timeline::timeline(STEPS, 0)
            .lane(lane("A very long lane label", [Span::new(0, 4)]))
            .on_select(Message::Step),
    )
    .width(160)
    .into();
    let mut ui = Simulator::with_size(Settings::default(), Size::new(160.0, 200.0), element);
    ui.point_at(Point::new(150.0, TRACK_HEIGHT / 2.0));
    ui.simulate([pressed(), released()]);
    assert_eq!(
        ui.into_messages().collect::<Vec<_>>(),
        vec![Message::Step(4)]
    );
}

mod support;

fn focused_view(current: &usize) -> Element<'_, Message> {
    iced::widget::container(timeline::timeline(STEPS, *current).on_select(Message::Step))
        .width(WIDTH)
        .into()
}

fn step(current: &mut usize, Message::Step(step): Message) {
    *current = step;
}

fn key(named: iced::keyboard::key::Named) -> iced::keyboard::Key {
    iced::keyboard::Key::Named(named)
}

#[test]
fn keys_act_only_after_the_timeline_is_pressed() {
    use iced::keyboard::key::Named;

    let mut ui = support::Harness::new(2, focused_view, step);
    assert!(!ui.tap(key(Named::ArrowRight)), "not pressed yet");
    assert_eq!(ui.state, 2);

    ui.click(Point::new(step_x(2), TRACK_HEIGHT / 2.0));
    assert!(ui.tap(key(Named::ArrowRight)));
    assert_eq!(ui.state, 3);
    ui.tap(key(Named::End));
    assert_eq!(ui.state, 4);

    // A press elsewhere hands the keys back to the rest of the app.
    ui.click(Point::new(step_x(2), 150.0));
    assert!(!ui.tap(key(Named::Home)));
    assert_eq!(ui.state, 4);
}

#[test]
fn tab_focus_also_gives_the_timeline_its_keys() {
    use iced::keyboard::key::Named;

    let mut ui = support::Harness::new(0, focused_view, step);
    ui.focus_next();
    assert!(ui.tap(key(Named::ArrowRight)));
    assert_eq!(ui.state, 1);
}

#[derive(Debug, Clone)]
enum Beside {
    Step(usize),
    Typed,
}

#[derive(Debug)]
struct Screen {
    current: usize,
    enabled: bool,
}

/// The timeline with a text input after it, so Tab has somewhere to go.
fn beside_view(screen: &Screen) -> Element<'_, Beside> {
    let line = timeline::timeline(STEPS, screen.current);
    let line = if screen.enabled {
        line.on_select(Beside::Step)
    } else {
        line
    };
    iced::widget::column![
        iced::widget::container(line).width(WIDTH),
        iced::widget::text_input("", "").on_input(|_| Beside::Typed),
    ]
    .into()
}

fn beside_update(screen: &mut Screen, message: Beside) {
    if let Beside::Step(step) = message {
        screen.current = step;
    }
}

#[test]
fn tab_to_another_widget_hands_the_keys_back() {
    use iced::keyboard::key::Named;

    let screen = Screen {
        current: 2,
        enabled: true,
    };
    let mut ui = support::Harness::new(screen, beside_view, beside_update);
    ui.click(Point::new(step_x(2), TRACK_HEIGHT / 2.0));
    ui.focus_next();
    ui.focus_next();
    ui.tap(key(Named::ArrowRight));
    assert_eq!(ui.state.current, 2, "the text input has the keys now");
}

#[test]
fn a_timeline_disabled_while_focused_gives_up_its_focus() {
    use iced::keyboard::key::Named;

    let screen = Screen {
        current: 2,
        enabled: true,
    };
    let mut ui = support::Harness::new(screen, beside_view, beside_update);
    ui.focus_next();
    ui.state.enabled = false;
    ui.focus_next();
    ui.state.enabled = true;
    ui.tap(key(Named::ArrowRight));
    assert_eq!(ui.state.current, 2, "only the text input is focused");
}

#[test]
fn a_drag_back_to_the_current_step_within_one_batch_sends_it() {
    let mut ui = simulator(timeline::timeline(STEPS, 2).on_select(Message::Step).into());
    let y = TRACK_HEIGHT / 2.0;
    ui.point_at(Point::new(step_x(2), y));
    ui.simulate([
        moved(step_x(2), y),
        pressed(),
        moved(step_x(3), y),
        moved(step_x(2), y),
        released(),
    ]);
    assert_eq!(
        ui.into_messages().collect::<Vec<_>>(),
        vec![Message::Step(3), Message::Step(2)]
    );
}

#[test]
fn a_changed_keymap_is_used() {
    use iced::keyboard::key::Named;
    use iced_cube::Chord;

    fn view(current: &usize) -> Element<'_, Message> {
        let keymap = timeline::default_keymap()
            .unbind(&Chord::named(Named::ArrowRight))
            .bind(Chord::character('l'), Action::Next);
        iced::widget::container(
            timeline::timeline(STEPS, *current)
                .keymap(keymap)
                .on_select(Message::Step),
        )
        .width(WIDTH)
        .into()
    }
    let mut ui = support::Harness::new(0, view, step);
    ui.focus_next();
    assert!(!ui.tap(key(Named::ArrowRight)));
    ui.tap(iced::keyboard::Key::Character("l".into()));
    assert_eq!(ui.state, 1);
}

#[derive(Debug, Clone, PartialEq)]
enum Hover {
    Step(usize),
    Over(Option<usize>),
}

fn hovering(current: usize) -> Element<'static, Hover> {
    timeline::timeline(STEPS, current)
        .on_select(Hover::Step)
        .on_hover(Hover::Over)
        .into()
}

#[test]
fn hovering_reports_each_step_under_the_pointer_once_and_none_on_leaving() {
    let mut ui = Simulator::with_size(Settings::default(), Size::new(WIDTH, 200.0), hovering(0));
    let y = TRACK_HEIGHT / 2.0;
    ui.simulate([
        moved(step_x(1), y),
        moved(step_x(1) + 3.0, y),
        moved(step_x(3), y),
        // Below the timeline is off it.
        moved(step_x(3), 150.0),
        moved(step_x(2), y),
        Event::Mouse(mouse::Event::CursorLeft),
    ]);
    assert_eq!(
        ui.into_messages().collect::<Vec<_>>(),
        vec![
            Hover::Over(Some(1)),
            Hover::Over(Some(3)),
            Hover::Over(None),
            Hover::Over(Some(2)),
            Hover::Over(None),
        ]
    );
}

#[test]
fn hovering_never_selects_and_a_press_still_does() {
    let mut ui = Simulator::with_size(Settings::default(), Size::new(WIDTH, 200.0), hovering(0));
    let y = TRACK_HEIGHT / 2.0;
    ui.point_at(Point::new(step_x(4), y));
    ui.simulate([moved(step_x(4), y), pressed(), released()]);
    assert_eq!(
        ui.into_messages().collect::<Vec<_>>(),
        vec![Hover::Over(Some(4)), Hover::Step(4)]
    );
}

#[test]
fn a_read_only_timeline_still_reports_hover_but_never_selects() {
    let element: Element<'_, Hover> = timeline::timeline(STEPS, 0).on_hover(Hover::Over).into();
    let mut ui = Simulator::with_size(Settings::default(), Size::new(WIDTH, 200.0), element);
    let y = TRACK_HEIGHT / 2.0;
    ui.point_at(Point::new(step_x(2), y));
    ui.simulate([moved(step_x(2), y), pressed(), released()]);
    assert_eq!(
        ui.into_messages().collect::<Vec<_>>(),
        vec![Hover::Over(Some(2))]
    );
}

#[test]
fn dragging_sends_selections_and_no_hover() {
    let mut ui = Simulator::with_size(Settings::default(), Size::new(WIDTH, 200.0), hovering(0));
    let y = TRACK_HEIGHT / 2.0;
    ui.point_at(Point::new(step_x(1), y));
    ui.simulate([
        moved(step_x(1), y),
        pressed(),
        moved(step_x(3), y),
        released(),
        moved(step_x(2), y),
    ]);
    assert_eq!(
        ui.into_messages().collect::<Vec<_>>(),
        vec![
            Hover::Over(Some(1)),
            Hover::Step(1),
            Hover::Step(3),
            Hover::Over(Some(2)),
        ]
    );
}

/// Seconds between steps that bunch up early and then wait a long time.
const TIMES: [u64; 5] = [0, 1, 2, 3, 60];

fn times() -> [Duration; 5] {
    TIMES.map(Duration::from_secs)
}

/// The x of timed step `index` on a timeline with no lanes.
fn timed_x(timing: &Timing, index: usize) -> f32 {
    let bounds = iced::Rectangle::new(Point::ORIGIN, Size::new(WIDTH, TRACK_HEIGHT));
    let track = track_bounds(bounds, 0.0);
    track.x + track.width * timing.positions()[index]
}

#[test]
fn timed_steps_are_picked_where_their_time_puts_them() {
    let timing = Timing::new(&times(), None, None);
    let x = timed_x(&timing, 3);
    // Evenly spread, step 3 would sit far to the right of here.
    assert!(x < step_x(2));
    let mut ui = simulator(
        timeline::timeline(STEPS, 0)
            .times(times())
            .on_select(Message::Step)
            .into(),
    );
    ui.point_at(Point::new(x, TRACK_HEIGHT / 2.0));
    ui.simulate([pressed(), released()]);
    ui.point_at(Point::new(step_x(3), TRACK_HEIGHT / 2.0));
    ui.simulate([pressed(), released()]);
    assert_eq!(
        ui.into_messages().collect::<Vec<_>>(),
        vec![Message::Step(3), Message::Step(4)]
    );
}

#[test]
fn a_compressed_gap_brings_the_late_step_closer() {
    let gap = Duration::from_secs(1);
    let timing = Timing::new(&times(), None, Some(gap));
    assert_eq!(timing.breaks().len(), 1);
    let x = timed_x(&timing, 3);
    assert!(
        x > step_x(2),
        "the early steps spread out once the wait is short"
    );
    let mut ui = simulator(
        timeline::timeline(STEPS, 0)
            .times(times())
            .compress_gaps(gap)
            .on_select(Message::Step)
            .into(),
    );
    ui.point_at(Point::new(x, TRACK_HEIGHT / 2.0));
    ui.simulate([pressed(), released()]);
    assert_eq!(
        ui.into_messages().collect::<Vec<_>>(),
        vec![Message::Step(3)]
    );
}

#[test]
fn hovering_a_timed_timeline_reports_the_step_by_time() {
    let timing = Timing::new(&times(), None, None);
    let element: Element<'_, Hover> = timeline::timeline(STEPS, 0)
        .times(times())
        .on_select(Hover::Step)
        .on_hover(Hover::Over)
        .into();
    let mut ui = Simulator::with_size(Settings::default(), Size::new(WIDTH, 200.0), element);
    ui.simulate([moved(timed_x(&timing, 2), TRACK_HEIGHT / 2.0)]);
    assert_eq!(
        ui.into_messages().collect::<Vec<_>>(),
        vec![Hover::Over(Some(2))]
    );
}

#[test]
fn the_ruler_adds_a_row_below_the_track() {
    let element: Element<'_, Message> = iced::widget::column![
        timeline::timeline(STEPS, 0)
            .times(times())
            .ruler(true)
            .on_select(Message::Step),
        iced::widget::text("Below"),
    ]
    .into();
    let mut ui = simulator(element);
    let below = ui.find("Below").expect("text under the timeline").bounds();
    assert_eq!(below.y, TRACK_HEIGHT + RULER_HEIGHT);

    // A press on the ruler row scrubs like the track.
    ui.point_at(Point::new(WIDTH - 2.0, TRACK_HEIGHT + RULER_HEIGHT / 2.0));
    ui.simulate([pressed(), released()]);
    assert_eq!(
        ui.into_messages().collect::<Vec<_>>(),
        vec![Message::Step(4)]
    );
}

#[cfg(feature = "icedwright")]
#[path = "support/semantic.rs"]
mod semantic;

#[cfg(feature = "icedwright")]
#[test]
fn a_timed_timeline_reports_when_the_current_step_began() {
    let element: Element<'_, Message> = timeline::timeline(STEPS, 4)
        .times(times())
        .ruler(true)
        .on_select(Message::Step)
        .into();
    assert_eq!(
        semantic::yaml(element),
        "- slider \"Timeline\" [disabled=false] [focused=false] [focusable] [value=4] [min=0] [max=4] \
         [step=1] [prop:time_ms=\"60000\"]\n"
    );
}

#[cfg(feature = "icedwright")]
#[test]
fn the_timeline_reports_itself_as_a_slider_over_its_steps() {
    let element: Element<'_, Message> = timeline::timeline(STEPS, 2)
        .label("Steps")
        .on_select(Message::Step)
        .into();
    assert_eq!(
        semantic::yaml(element),
        "- slider \"Steps\" [disabled=false] [focused=false] [focusable] [value=2] [min=0] [max=4] [step=1]\n"
    );
    let disabled: Element<'_, Message> = timeline::timeline(STEPS, 0).into();
    assert_eq!(
        semantic::yaml(disabled),
        "- slider \"Timeline\" [disabled] [value=0] [min=0] [max=4] [step=1]\n"
    );
}

/// Moves the timeline from `current` to `value` as icedwright's
/// `set_value` does: a drag from the value's place to the new one, both
/// mapped evenly along the slider's reported bounds. Returns the last step
/// it sent.
#[cfg(feature = "icedwright")]
fn set_value(steps: &[Tone], current: usize, value: usize) -> Option<usize> {
    let view = || -> Element<'_, Message> {
        timeline::timeline(steps.iter().copied(), current)
            .on_select(Message::Step)
            .into()
    };
    let mut recorder = semantic::Recorder::default();
    let tree = recorder.tree(view());
    let Some(slider) = tree
        .iter()
        .find(|node| node.role == icedwright_types::Role::Slider)
    else {
        panic!("no slider");
    };
    let bounds = slider.bounds;
    let last = steps.len().saturating_sub(1).max(1) as f32;
    let at = |index: usize| {
        Point::new(
            bounds.x + bounds.width * index as f32 / last,
            bounds.y + bounds.height / 2.0,
        )
    };
    let from = Point::new(
        at(current)
            .x
            .clamp(bounds.x + 0.5, bounds.x + bounds.width - 0.5),
        at(current).y,
    );
    let to = at(value);
    let mut sent = recorder.events(
        view(),
        mouse::Cursor::Available(from),
        &[moved(from.x, from.y), pressed()],
    );
    sent.extend(recorder.events(
        view(),
        mouse::Cursor::Available(to),
        &[moved(to.x, to.y), released()],
    ));
    sent.into_iter().map(|Message::Step(step)| step).next_back()
}

#[cfg(feature = "icedwright")]
#[test]
fn an_even_value_lands_on_its_step_from_any_other() {
    for current in 0..STEPS.len() {
        for value in 0..STEPS.len() {
            let expected = (value != current).then_some(value);
            assert_eq!(
                set_value(&STEPS, current, value),
                expected,
                "from {current} to {value}"
            );
        }
    }
}

#[cfg(feature = "icedwright")]
#[test]
fn an_even_value_lands_on_its_step_when_ticks_are_closer_than_the_playhead() {
    // Under two pixels apart, well inside the playhead's radius.
    let steps = [Tone::Neutral; 200];
    for value in [1, 2, 99, 100, 198, 199] {
        assert_eq!(set_value(&steps, 0, value), Some(value), "to {value}");
    }
}
