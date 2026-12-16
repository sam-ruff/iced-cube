//! Renders stories in a phone-sized preview, where rows of cards wrap and the
//! story grows taller than its frame instead of being squeezed.

use gallery::app::Mode;
use gallery::{FONT, FONT_FILES, Gallery, ThemeChoice};
use iced::Size;
use iced_test::simulator::Simulator;

/// A 360px phone leaves a 328px preview frame.
const PHONE: Size = Size::new(328.0, 280.0);

fn open(id: &str) -> Gallery {
    iced_cube::theme::set_font(FONT);
    Gallery::new(Mode::Single, Some(id), ThemeChoice::Light)
}

fn render(gallery: &Gallery) -> Simulator<'_, gallery::Message> {
    let settings = iced::Settings {
        default_font: FONT,
        fonts: FONT_FILES.iter().map(|font| (*font).into()).collect(),
        ..iced::Settings::default()
    };
    Simulator::with_size(settings, PHONE, gallery.view())
}

#[test]
fn stat_cards_stack_at_full_size_on_a_phone() {
    let gallery = open("card/stats");
    let mut ui = render(&gallery);
    let revenue = ui.find("Revenue").expect("first card").bounds();
    let churn = ui.find("Churn").expect("last card").bounds();

    assert_eq!(revenue.x, churn.x, "cards share one column");
    assert!(churn.y > PHONE.height, "the last card sits below the fold");

    let badge = ui.find("+20.1% this month").expect("badge").bounds();
    assert!(
        badge.height < 20.0,
        "badge on one line, got {}",
        badge.height
    );
}

#[test]
fn alignment_panels_keep_their_badges_on_one_line() {
    let gallery = open("stack/alignment");
    let mut ui = render(&gallery);
    for label in ["A longer label", "Medium one"] {
        let bounds = ui.find(label).expect("badge").bounds();
        assert!(bounds.height < 20.0, "{label}: {}", bounds.height);
    }
}

#[test]
fn settings_footer_fits_the_card() {
    let gallery = open("showcase/settings");
    let mut ui = render(&gallery);
    let title = ui.find("Preferences").expect("title").bounds();
    let save = ui.find("Save").expect("save button").bounds();
    // The card is centred, so its right edge mirrors the left edge of its title.
    let card_right = PHONE.width - title.x;
    assert!(
        save.x + save.width <= card_right,
        "Save ends at {}",
        save.x + save.width
    );
}

#[test]
fn accordion_questions_and_answers_fit_a_phone_preview() {
    iced_cube::theme::set_font(FONT);
    for width in [328.0, 358.0] {
        for choice in [ThemeChoice::Light, ThemeChoice::Dark] {
            let gallery = Gallery::new(Mode::Single, Some("accordion/single"), choice);
            let settings = iced::Settings {
                default_font: FONT,
                fonts: FONT_FILES.iter().map(|font| (*font).into()).collect(),
                ..iced::Settings::default()
            };
            let mut ui = Simulator::with_size(settings, Size::new(width, 280.0), gallery.view());
            let labels = [
                "How long does shipping take?",
                "Can I return an item?",
                "How do I contact support?",
            ];
            for label in labels {
                let bounds = ui.find(label).expect("question is rendered").bounds();
                assert!(bounds.height < 24.0, "{label} wraps: {bounds:?}");
                assert!(bounds.x >= 0.0 && bounds.x + bounds.width <= width);
            }
            let answer = ui
                .find("Orders leave the warehouse within two working days.")
                .expect("open answer is rendered")
                .bounds();
            let next = ui.find(labels[1]).expect("next question").bounds();
            assert!(answer.height > 20.0, "body text wraps at narrow widths");
            assert!(
                answer.y + answer.height < next.y,
                "answer clears the next header"
            );
            assert!(answer.x >= 0.0 && answer.x + answer.width <= width);
            ui.click(labels[1])
                .expect("next question remains clickable");
            assert_eq!(ui.into_messages().count(), 1);
        }
    }
}

#[test]
fn payments_become_cards_that_fit_the_phone() {
    let gallery = open("data-table/default");
    let mut ui = render(&gallery);
    for text in [
        "Columns",
        "Paid",
        "Processing",
        "ken99@example.com",
        "$316.00",
        "monserrat44@example.com",
    ] {
        let bounds = ui.find(text).expect(text).bounds();
        assert!(
            bounds.x >= 0.0 && bounds.x + bounds.width <= PHONE.width,
            "{text} runs off the edge: {bounds:?}"
        );
        assert!(bounds.height < 24.0, "{text} wraps: {bounds:?}");
    }
    let email = ui.find("ken99@example.com").expect("card line").bounds();
    let label = ui.find("Email").expect("line label").bounds();
    assert_eq!(
        email.center_y().round(),
        label.center_y().round(),
        "a labelled line"
    );
}

#[test]
fn a_long_file_name_ends_in_an_ellipsis_on_a_phone() {
    let gallery = open("tree/file-explorer");
    let mut ui = render(&gallery);
    let name = ui
        .find("a_file_whose_name_is_far_too_long_for_the_row.rs")
        .expect("the full name is reported")
        .bounds();
    assert!(
        name.x + name.width <= PHONE.width,
        "ends at {}",
        name.x + name.width
    );
    assert!(name.height <= 20.0, "one line, got {}", name.height);
}

/// Asserts each label sits inside the phone preview on one line.
fn fits_on_one_line(ui: &mut iced_test::Simulator<'_, gallery::Message>, labels: &[&str]) {
    for &label in labels {
        let bounds = ui
            .find(label)
            .unwrap_or_else(|error| panic!("{label}: {error}"))
            .bounds();
        assert!(
            bounds.x >= 0.0 && bounds.x + bounds.width <= PHONE.width,
            "{label} runs off the edge: {bounds:?}"
        );
        assert!(bounds.height < 24.0, "{label} wraps: {bounds:?}");
    }
}

#[test]
fn a_long_list_fits_a_phone() {
    let gallery = open("virtual-list/large");
    let mut ui = render(&gallery);
    fits_on_one_line(&mut ui, &["#10000", "Avery", "$12.00", "#10003"]);
}

#[test]
fn the_shape_inspector_fits_a_phone_on_one_line_per_row() {
    for choice in [ThemeChoice::Light, ThemeChoice::Dark] {
        iced_cube::theme::set_font(FONT);
        let gallery = Gallery::new(Mode::Single, Some("property-grid/inspector"), choice);
        let mut ui = render(&gallery);
        for label in [
            "Id", "rect-12", "Layout", "Width", "160px", "Height", "96px",
        ] {
            let bounds = ui.find(label).expect(label).bounds();
            assert!(
                bounds.x >= 0.0 && bounds.x + bounds.width <= PHONE.width,
                "{label} runs off the edge: {bounds:?}"
            );
            assert!(bounds.height <= 20.0, "{label} wraps: {bounds:?}");
        }
        let name = ui.find("Width").expect("name").bounds();
        let value = ui.find("160px").expect("value").bounds();
        assert_eq!(
            name.center_y().round(),
            value.center_y().round(),
            "name and value share a row"
        );
        let description = ui
            .find("Width of the bounding box, before rotation.")
            .expect("description")
            .bounds();
        assert!(
            description.x + description.width <= PHONE.width,
            "the description wraps inside the grid: {description:?}"
        );
    }
}

#[test]
fn a_long_json_value_ends_in_an_ellipsis_beside_the_copy_buttons_on_a_phone() {
    let gallery = open("json-viewer/copy");
    let mut ui = render(&gallery);
    let url = ui
        .find("\"postgres://billing@db:5432/billing\"")
        .expect("the full value is reported")
        .bounds();
    assert!(
        url.x + url.width <= PHONE.width,
        "ends at {}",
        url.x + url.width
    );
    assert!(url.height <= 20.0, "one line, got {}", url.height);
    let key = ui.find("env").expect("highlighted row").bounds();
    assert!(key.height <= 20.0, "one line, got {}", key.height);
}

#[test]
fn the_json_search_bar_fits_a_phone() {
    let gallery = open("json-viewer/search");
    let mut ui = render(&gallery);
    let count = ui.find("1 of 2").expect("match count").bounds();
    assert!(count.height <= 18.0, "one line, got {}", count.height);
    assert!(
        count.x + count.width < PHONE.width - 3.0 * 32.0,
        "room for the buttons, ends at {}",
        count.x + count.width
    );
    let field = ui.find("america").expect("search text").bounds();
    assert!(field.width > 40.0 && field.x >= 0.0, "{field:?}");
}

#[test]
fn document_tabs_scroll_to_the_active_tab_on_a_phone() {
    let gallery = open("document-tabs/editor");
    let mut ui = render(&gallery);
    for label in ["main.rs", "parser.rs", "notes.md"] {
        let bounds = ui.find(label).expect("tab label").bounds();
        assert!(bounds.height < 24.0, "{label} on one line");
    }
    let found = ui.find("parser.rs").expect("active tab");
    let active = found.visible_bounds().expect("the active tab is visible");
    assert_eq!(active.width, found.bounds().width, "shown in full");
    assert!(active.x >= 0.0, "starts at {}", active.x);
    assert!(
        active.x + active.width <= PHONE.width,
        "ends at {}",
        active.x + active.width
    );
}

#[test]
fn the_log_toolbar_stacks_and_its_lines_fit_a_phone() {
    let gallery = open("log-viewer/live");
    let mut ui = render(&gallery);
    fits_on_one_line(
        &mut ui,
        &[
            "Trace 2",
            "Debug 3",
            "Info 7",
            "Warn 1",
            "Error 1",
            "09:41:03.900",
        ],
    );
    let search = ui.find("Search messages").expect("search").bounds();
    assert!(search.x + search.width <= PHONE.width, "search: {search:?}");
    let trace = ui.find("Trace 2").expect("filter").bounds();
    assert!(trace.y > search.y, "the filters sit below the search");
}

#[test]
fn every_theme_token_remains_readable_in_two_columns_on_a_phone() {
    for width in [328.0, 358.0] {
        let gallery = open("theme/tokens");
        let settings = iced::Settings {
            default_font: FONT,
            fonts: FONT_FILES.iter().map(|font| (*font).into()).collect(),
            ..iced::Settings::default()
        };
        let mut ui = Simulator::with_size(settings, Size::new(width, 260.0), gallery.view());
        for name in [
            "background",
            "foreground",
            "muted",
            "muted_foreground",
            "border",
            "ring",
            "primary",
            "secondary",
            "accent",
            "destructive",
            "success",
            "warning",
        ] {
            let bounds = ui.find(name).expect("token label").bounds();
            assert!(
                bounds.width > 0.0 && bounds.height <= 18.0,
                "{name}: {bounds:?}"
            );
            assert!(
                bounds.x >= 0.0 && bounds.x + bounds.width <= width,
                "{name}: {bounds:?}"
            );
        }
        let background = ui.find("background").expect("first token").bounds();
        let foreground = ui.find("foreground").expect("second token").bounds();
        let muted = ui.find("muted").expect("third token").bounds();
        assert_eq!(background.y, foreground.y);
        assert!(muted.y > background.y);
    }
}

/// Sends the preview one pointer move and applies what the story sends
/// back, such as a sidebar noticing the narrow width.
fn settle(gallery: &mut Gallery) {
    let messages: Vec<gallery::Message> = {
        let mut ui = render(gallery);
        let _ = ui.simulate([iced::Event::Mouse(iced::mouse::Event::CursorMoved {
            position: iced::Point::new(200.0, 200.0),
        })]);
        ui.into_messages().collect()
    };
    for message in messages {
        let _ = gallery.update(message);
    }
}

#[test]
fn the_sidebar_is_a_closed_drawer_on_a_phone() {
    let mut gallery = open("sidebar/default");
    settle(&mut gallery);
    let mut ui = render(&gallery);
    assert!(ui.find("Dashboard").is_err(), "navigation hidden");
    let title = ui.find("Everything in this project, in one place.");
    let title = title.expect("page content").bounds();
    assert!(
        title.x < 64.0,
        "content uses the width, starts at {}",
        title.x
    );
}

#[test]
fn nested_panels_stack_on_a_phone() {
    let gallery = open("resizable-panel/nested");
    let mut ui = render(&gallery);
    let files = ui.find("Files").expect("files pane").bounds();
    let editor = ui.find("Editor").expect("editor pane").bounds();
    let terminal = ui.find("Terminal").expect("terminal pane").bounds();
    assert!(files.y < editor.y && editor.y < terminal.y, "one column");
    let centre = |bounds: iced::Rectangle| bounds.x + bounds.width / 2.0;
    assert!((centre(files) - centre(editor)).abs() < 1.0);
}

#[test]
fn the_editor_and_preview_stack_on_a_phone() {
    let gallery = open("split-pane/editor-preview");
    let mut ui = render(&gallery);
    let heading = ui.find("Fixes").expect("preview heading").bounds();
    assert!(
        heading.y > 150.0,
        "preview below the editor at {}",
        heading.y
    );
    assert!(heading.width < PHONE.width, "preview fits the frame");
}

#[test]
fn a_submenu_never_covers_its_parent_row_on_a_phone() {
    iced_cube::theme::set_font(FONT);
    for width in [328.0, 358.0, 720.0] {
        let gallery = Gallery::new(
            Mode::Single,
            Some("dropdown-menu/submenu"),
            ThemeChoice::Light,
        );
        let settings = iced::Settings {
            default_font: FONT,
            fonts: FONT_FILES.iter().map(|font| (*font).into()).collect(),
            ..iced::Settings::default()
        };
        let mut ui = Simulator::with_size(settings, Size::new(width, 340.0), gallery.view());
        let parent = ui.find("More tools").expect("parent row").bounds();
        let child = ui.find("Save page as").expect("open submenu").bounds();
        assert!(child.x + child.width <= width, "{width}: submenu fits");
        if width >= 720.0 {
            assert!(child.x >= parent.x + parent.width, "beside its row");
        }
        // A press on the parent label reaches the parent row only when no
        // submenu covers it.
        for x in [
            parent.x + 2.0,
            parent.center_x(),
            parent.x + parent.width - 2.0,
        ] {
            ui.point_at(iced::Point::new(x, parent.center_y()));
            let _ = ui.simulate(iced_test::simulator::click());
        }
        let messages = format!("{:?}", ui.into_messages().collect::<Vec<_>>());
        assert!(messages.contains("MoreTools"), "{width}: {messages}");
        for covered in ["SavePage", "Shortcut", "NameWindow", "DevTools"] {
            assert!(!messages.contains(covered), "{width}: {messages}");
        }
    }
}

#[test]
fn collapsible_panels_keep_their_minimums_on_a_phone() {
    let gallery = open("resizable-panel/collapsible");
    let mut ui = render(&gallery);
    let archive = ui.find("Archive").expect("folders stay open").bounds();
    let hide = ui.find("Hide").expect("toggle").bounds();
    assert!(archive.x < hide.x, "folders beside the messages");
    assert!(hide.height < 24.0, "button label on one line");
    // The label, the button's own padding, then the pane's padding, the
    // card's border and the gallery's padding.
    let right = hide.x + hide.width + 12.0 + 16.0 + 1.0 + 24.0;
    assert!(
        right <= PHONE.width,
        "button fits its pane, ends at {right}"
    );
}

/// A calendar fills its frame, so it is checked in a frame as tall as a
/// phone gives it.
fn render_tall(gallery: &Gallery) -> Simulator<'_, gallery::Message> {
    let settings = iced::Settings {
        default_font: FONT,
        fonts: FONT_FILES.iter().map(|font| (*font).into()).collect(),
        ..iced::Settings::default()
    };
    Simulator::with_size(settings, Size::new(PHONE.width, 560.0), gallery.view())
}

/// Whether `label` is drawn on one line inside the frame, clear of the
/// gallery's padding.
fn inside(ui: &mut Simulator<'_, gallery::Message>, label: &str) -> bool {
    let Ok(target) = ui.find(label) else {
        return false;
    };
    let bounds = target.bounds();
    bounds.x >= 24.0 && bounds.x + bounds.width <= PHONE.width - 24.0 && bounds.height < 24.0
}

#[test]
fn the_calendar_header_fits_a_phone_in_every_view() {
    for (story, title, view) in [
        ("calendar/month", "June 2026", "Month"),
        ("calendar/week", "15 - 21 Jun 2026", "Week"),
        ("calendar/agenda", "June 2026", "Schedule"),
        ("calendar/year", "2026", "Year"),
    ] {
        let gallery = open(story);
        let mut ui = render_tall(&gallery);
        for label in ["Today", title, view] {
            assert!(inside(&mut ui, label), "{story}: {label}");
        }
        // The title and the menu of views share a line above the buttons.
        let title = ui.find(title).expect("title").bounds();
        let menu = ui.find(view).expect("menu").bounds();
        let today = ui.find("Today").expect("today").bounds();
        assert!(title.x + title.width <= menu.x, "{story}: side by side");
        assert!(today.y > menu.y + menu.height, "{story}: buttons below");
    }
}

#[test]
fn a_year_on_a_phone_is_one_month_wide() {
    let gallery = open("calendar/year");
    let mut ui = render_tall(&gallery);
    let january = ui.find("January").expect("first month").bounds();
    let february = ui.find("February").expect("second month").bounds();
    assert_eq!(january.x, february.x, "months stack");
    assert!(february.y > january.y);
    assert!(january.x >= 24.0 && january.x + 7.0 * 32.0 <= PHONE.width - 24.0);
}

#[test]
fn a_month_on_a_phone_lists_the_day_under_dots() {
    let gallery = open("calendar/month");
    let mut ui = render_tall(&gallery);
    assert!(ui.find("Conference").is_err(), "no bars across the days");
    for label in [
        "Thursday 18 June (today)",
        "Design review",
        "Lunch with Ada",
    ] {
        assert!(inside(&mut ui, label), "{label}");
    }
    // All seven days of a week share the width.
    let first = ui.find("8").expect("Monday").bounds();
    let last = ui.find("14").expect("Sunday").bounds();
    assert_eq!(first.y, last.y);
    assert!(last.x + last.width <= PHONE.width - 24.0);
}

#[test]
fn a_week_on_a_phone_shows_one_day_at_full_width() {
    let gallery = open("calendar/week");
    let mut ui = render_tall(&gallery);
    assert!(ui.find("Planning").is_err(), "Tuesday is not on show");
    for label in ["Lunch with Ada", "Design review", "Interview", "15", "21"] {
        assert!(inside(&mut ui, label), "{label}");
    }
    assert!(ui.find("12:30-13:30").is_ok(), "room for the whole time");
}

#[test]
fn the_skipping_controls_wrap_onto_a_phone() {
    let gallery = open("calendar/skipping");
    let mut ui = render_tall(&gallery);
    for label in [
        "Select an occurrence, then:",
        "Skip this one",
        "Restore all",
        "June 2026",
    ] {
        assert!(inside(&mut ui, label), "{label}");
    }
}

#[test]
fn reminder_cards_wrap_their_buttons_on_a_phone() {
    let gallery = open("calendar/missed");
    let mut ui = render_tall(&gallery);
    for label in ["Retro", "Wait 5 minutes", "Snooze 10 minutes", "Dismiss"] {
        assert!(inside(&mut ui, label), "{label}");
    }
    assert!(inside(&mut ui, "Missed, 17 h 30 min late"));
}

#[test]
fn every_tab_fits_a_phone_without_scrolling() {
    for (story, labels) in [
        (
            "tabs/underline",
            &["Home", "Feed", "Settings", "Billing"][..],
        ),
        ("tabs/keyboard", &["First", "Second", "Third", "Fourth"][..]),
        ("tabs/app-wide", &["Inbox", "Drafts", "Sent"][..]),
    ] {
        let gallery = open(story);
        let mut ui = render(&gallery);
        for label in labels {
            let bounds = ui.find(*label).map(|found| found.bounds());
            assert!(inside(&mut ui, label), "{story}: {label} at {bounds:?}");
        }
    }
}

#[test]
fn image_compare_mode_labels_fit_a_phone() {
    let gallery = open("image-compare/modes");
    let mut ui = render(&gallery);
    for label in ["Side by side", "Overlay", "Slider"] {
        assert!(inside(&mut ui, label), "{label}");
    }
}
