//! Every story's interactive parts tell icedwright whether they are enabled,
//! carry a name, and can be reached with Tab, so a test can act on them by
//! role and name.
#![cfg(feature = "icedwright")]

use gallery::app::Mode;
use gallery::registry::{Meta, WIDTH};
use gallery::stories::ALL;
use gallery::{FONT, Gallery, ThemeChoice};
use iced::futures::executor::block_on;
use iced::{Pixels, Size};
use iced_test::core::renderer::Headless;
use iced_test::renderer::Renderer;
use iced_test::runtime::user_interface::{Cache, UserInterface};
use icedwright_protocol::RawWindowInfo;
use icedwright_semantics::{Kind, Node, SemanticTree, WindowId, collect};
use icedwright_types::{Role, ScaleFactor};

/// Roles a person acts on.
const INTERACTIVE: &[Role] = &[
    Role::Button,
    Role::ToggleButton,
    Role::CheckBox,
    Role::RadioButton,
    Role::Switch,
    Role::Link,
    Role::Tab,
    Role::MenuItem,
    Role::MenuItemCheckBox,
    Role::MenuItemRadio,
    Role::ListOption,
    Role::TextBox,
    Role::PasswordInput,
    Role::ComboBox,
    Role::Slider,
    Role::Splitter,
    Role::TreeItem,
];

/// Roles named by what they hold or by a label beside them, rather than by
/// a name of their own.
const NAMED_ELSEWHERE: &[Role] = &[
    Role::TextBox,
    Role::PasswordInput,
    Role::ComboBox,
    Role::Splitter,
];

/// Standalone controls, which take focus themselves rather than through a
/// composite such as a tab list, tree or menu.
const STANDALONE: &[Role] = &[
    Role::Button,
    Role::ToggleButton,
    Role::CheckBox,
    Role::RadioButton,
    Role::Switch,
    Role::Link,
];

/// Items of a composite, which takes focus as a whole and moves between its
/// items with its own keys. A control inside one is reached through it and
/// labelled by it.
const COMPOSITE_ITEMS: &[Role] = &[
    Role::Tab,
    Role::TreeItem,
    Role::Row,
    Role::ListItem,
    Role::ListOption,
    Role::MenuItem,
];

/// Components whose parts are reached another way: calendar entries through
/// the keymap the app resolves, and an input's clear button by editing the
/// field.
const REACHED_OTHERWISE: &[&str] = &["iced_cube::calendar", "iced_cube::input"];

/// Stories that lay a control out beside its own text instead of giving it
/// a label, so only the story could name it.
const NAMED_BY_THE_STORY: &[&str] = &[
    "switch/settings",
    "slider/disabled",
    "property-grid/inspector",
];

fn tree(meta: &Meta) -> SemanticTree {
    let Some(mut renderer) = block_on(<Renderer as Headless>::new(
        FONT,
        Pixels(16.0),
        Some("tiny-skia"),
    )) else {
        panic!("a headless renderer");
    };
    let gallery = Gallery::new(Mode::Single, Some(meta.id), ThemeChoice::Light);
    let size = Size::new(WIDTH as f32, meta.height as f32);
    let mut ui = UserInterface::build(gallery.view(), size, Cache::default(), &mut renderer);
    collect(
        &mut ui,
        &renderer,
        RawWindowInfo {
            id: WindowId(0),
            title: String::new(),
            size: icedwright_types::Size::new(size.width, size.height),
            scale_factor: ScaleFactor::default(),
        },
    )
}

fn label(node: &Node) -> String {
    format!("{} {:?}", node.role, node.name.as_deref().unwrap_or(""))
}

/// What is wrong with how a component reports `node` in `story`, if
/// anything.
fn gaps(story: &str, tree: &SemanticTree, node: &Node) -> Vec<&'static str> {
    let mut gaps = Vec::new();
    if node.states.disabled.is_none() {
        gaps.push("reports no enabled state");
    }
    let ancestors: Vec<&Node> = tree
        .ancestors(node.id)
        .filter_map(|id| tree.get(id))
        .collect();
    let in_item = ancestors
        .iter()
        .any(|ancestor| COMPOSITE_ITEMS.contains(&ancestor.role));
    let unnamed = node.name.as_deref().is_none_or(str::is_empty);
    let named_elsewhere =
        NAMED_ELSEWHERE.contains(&node.role) || in_item || NAMED_BY_THE_STORY.contains(&story);
    if unnamed && !named_elsewhere {
        gaps.push("has no name");
    }
    let enabled = node.states.disabled == Some(false);
    let reachable = node.states.focusable
        || in_item
        || ancestors.iter().any(|ancestor| ancestor.states.focusable)
        || matches!(&node.kind, Kind::Component(kind) if REACHED_OTHERWISE.contains(&kind.as_ref()))
        // The current crumb is where the reader already is.
        || (node.role == Role::Link && node.states.current == Some(true));
    if enabled && STANDALONE.contains(&node.role) && !reachable {
        gaps.push("cannot be reached with Tab");
    }
    gaps
}

#[test]
fn every_interactive_part_reports_its_role_name_state_and_focus() {
    iced_cube::theme::set_font(FONT);
    let mut found = Vec::new();
    for meta in ALL {
        let tree = tree(meta);
        for node in tree.iter() {
            let ours = matches!(node.kind, Kind::Component(_));
            if !ours || node.states.hidden || !INTERACTIVE.contains(&node.role) {
                continue;
            }
            for gap in gaps(meta.id, &tree, node) {
                found.push(format!("{}: {} {gap}", meta.id, label(node)));
            }
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}
