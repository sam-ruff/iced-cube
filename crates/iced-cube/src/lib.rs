//! Themeable application components for [iced](https://iced.rs).
//!
//! Every component sits behind a Cargo feature named after it, such as
//! `button` or `scroll-area`, and each group (`primitives`, `forms`,
//! `layout`, `navigation`, `overlay`, `feedback`, `application`, `data`)
//! enables its members. The default `full` feature enables all of them.
//!
//! ```no_run
//! # #[cfg(feature = "button")]
//! # fn main() {
//! use iced_cube::{button, lucide};
//! use iced_cube::primitives::button::Variant;
//!
//! #[derive(Debug, Clone)]
//! enum Message { Save }
//!
//! let save: iced::Element<'_, Message> = button("Save")
//!     .icon(lucide!(Save))
//!     .variant(Variant::Primary)
//!     .on_press(Message::Save)
//!     .into();
//! # }
//! # #[cfg(not(feature = "button"))]
//! # fn main() {}
//! ```

#![cfg_attr(docsrs, feature(doc_cfg))]

#[cfg(any(feature = "button", feature = "toggle", feature = "tooltip"))]
mod after_touch;
pub mod application;
pub mod click;
pub mod data;
#[cfg(feature = "input")]
mod editing;
pub mod feedback;
#[cfg(feature = "breadcrumb")]
mod fit;
#[cfg(any(
    feature = "accordion",
    feature = "bottom-nav",
    feature = "breadcrumb",
    feature = "button",
    feature = "checkbox",
    feature = "chip",
    feature = "image-compare",
    feature = "radio",
    feature = "select",
    feature = "slider",
    feature = "switch",
    feature = "tabs",
    feature = "timeline",
    feature = "toggle"
))]
mod focus;
pub mod forms;
#[cfg(feature = "toast")]
mod hit_slop;
pub mod icon;
#[cfg(feature = "slider")]
mod inert;
pub mod keys;
pub mod layout;
#[cfg(any(
    feature = "avatar",
    feature = "badge",
    feature = "button",
    feature = "fab",
    feature = "tabs",
    feature = "toggle"
))]
mod natural;
pub mod navigation;
pub mod overlay;
pub mod primitives;
#[cfg(any(feature = "rich-text-editor", feature = "selectable-text"))]
mod shaped;
#[cfg(any(feature = "dialog", feature = "sidebar", feature = "toast"))]
mod solid;
#[cfg(feature = "icedwright-locators")]
#[cfg_attr(docsrs, doc(cfg(feature = "icedwright-locators")))]
pub mod testing;
pub mod theme;
#[cfg(any(feature = "calendar", feature = "toast"))]
mod ticker;
#[cfg(any(
    feature = "calendar",
    feature = "data-table",
    feature = "document-tabs",
    feature = "json-viewer",
    feature = "property-grid",
    feature = "rich-text-editor",
    feature = "selectable-text",
    feature = "tappable",
    feature = "tooltip",
    feature = "tree",
    feature = "virtual-list"
))]
mod time;

pub use icon::{Glyph, Icon};
pub use keys::{Chord, Keymap};

#[cfg(feature = "command-palette")]
pub use application::command_palette;
#[cfg(feature = "formatting-toolbar")]
pub use application::formatting_toolbar;
#[cfg(feature = "menubar")]
pub use application::menubar;
#[cfg(feature = "status-bar")]
pub use application::status_bar;
#[cfg(feature = "toolbar")]
pub use application::toolbar;

#[cfg(feature = "calendar")]
pub use data::calendar;
#[cfg(feature = "data-table")]
pub use data::data_table;
#[cfg(feature = "image-compare")]
pub use data::image_compare;
#[cfg(feature = "json-viewer")]
pub use data::json_viewer;
#[cfg(feature = "log-viewer")]
pub use data::log_viewer;
#[cfg(feature = "property-grid")]
pub use data::property_grid;
#[cfg(feature = "timeline")]
pub use data::timeline;
#[cfg(feature = "tree")]
pub use data::tree;
#[cfg(feature = "virtual-list")]
pub use data::virtual_list;
#[cfg(feature = "selectable-text")]
pub use data::{selectable_text, selection_area};

#[cfg(feature = "alert")]
pub use feedback::alert;
#[cfg(feature = "badge")]
pub use feedback::badge;
#[cfg(feature = "chip")]
pub use feedback::chip;
#[cfg(feature = "progress")]
pub use feedback::progress;
#[cfg(feature = "spinner")]
pub use feedback::spinner;
#[cfg(feature = "avatar")]
pub use feedback::{avatar, avatar_group};

#[cfg(feature = "combobox")]
pub use forms::combobox;
#[cfg(feature = "multi-combobox")]
pub use forms::multi_combobox;
#[cfg(feature = "rich-text-editor")]
pub use forms::rich_text_editor;
#[cfg(feature = "select")]
pub use forms::select;
#[cfg(feature = "textarea")]
pub use forms::textarea;
#[cfg(feature = "field")]
pub use forms::{field, label};

#[cfg(feature = "accordion")]
pub use layout::accordion;
#[cfg(feature = "card")]
pub use layout::card;
#[cfg(feature = "resizable-panel")]
pub use layout::resizable_panel;
#[cfg(feature = "split-pane")]
pub use layout::split_pane;
#[cfg(feature = "stack")]
pub use layout::{hstack, vstack};

#[cfg(feature = "bottom-nav")]
pub use navigation::bottom_nav;
#[cfg(feature = "command")]
pub use navigation::command;
#[cfg(feature = "document-tabs")]
pub use navigation::document_tabs;
#[cfg(feature = "pagination")]
pub use navigation::pagination;
#[cfg(feature = "sidebar")]
pub use navigation::sidebar;
#[cfg(feature = "breadcrumb")]
pub use navigation::{breadcrumb, crumb};
#[cfg(feature = "tabs")]
pub use navigation::{tab, tabs};

#[cfg(feature = "context-menu")]
pub use overlay::context_menu;
#[cfg(feature = "dropdown-menu")]
pub use overlay::dropdown_menu;
#[cfg(feature = "popover")]
pub use overlay::popover;
#[cfg(feature = "tooltip")]
pub use overlay::tooltip;
#[cfg(feature = "dialog")]
pub use overlay::{alert_dialog, dialog};
#[cfg(feature = "toast")]
pub use overlay::{toast, toasts};

#[cfg(feature = "button")]
pub use primitives::button;
#[cfg(feature = "checkbox")]
pub use primitives::checkbox;
#[cfg(feature = "fab")]
pub use primitives::fab;
#[cfg(feature = "icon-button")]
pub use primitives::icon_button;
#[cfg(feature = "input")]
pub use primitives::input;
#[cfg(feature = "scroll-area")]
pub use primitives::scroll_area;
#[cfg(feature = "slider")]
pub use primitives::slider;
#[cfg(feature = "switch")]
pub use primitives::switch;
#[cfg(feature = "tappable")]
pub use primitives::tappable;
#[cfg(feature = "toggle")]
pub use primitives::toggle;
#[cfg(feature = "toggle-group")]
pub use primitives::toggle_group;
#[cfg(feature = "touch-clicks")]
pub use primitives::touch_clicks;
#[cfg(feature = "radio")]
pub use primitives::{radio, radio_group};
#[cfg(feature = "separator")]
pub use primitives::{separator, vertical_separator};
