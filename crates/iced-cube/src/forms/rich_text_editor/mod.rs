//! A rich text editor: bold, italic, underline, strikethrough, links,
//! text sizes, bulleted and numbered lists, drawn as they will look.
//!
//! The app owns a [`Content`] and applies every [`Action`] the editor sends
//! in `update`, as with iced's own text editor. The content keeps the
//! [`Document`], the selection and the undo history, so formatting from a
//! toolbar, a shortcut or the app is undone like typing. Read it back as
//! HTML with [`Content::html`] and as the plain-text alternative with
//! [`Content::plain_text`], and load a draft with [`Content::with_html`].
//! Where the text is kept or sent as plain text, read and write it as
//! Markdown with [`Content::markdown`] and [`Content::with_markdown`].
//!
//! The editor handles the usual keys: arrows, Home, End, Page Up and Page
//! Down (with Shift to select and Ctrl, or Alt on macOS, to move by word),
//! select all, copy, cut and paste. Undo, redo, word deletion, Escape and
//! the formatting chords are [`Shortcut`]s from the same set inputs and
//! textareas take, bound by [`default_keymap`]; pass a [`Shortcuts`] set to
//! [`RichTextEditor::shortcuts`] to switch some or all of them off, and
//! their keys reach the app instead.
//!
//! Copying puts plain text on the clipboard. Pasting that same text back
//! into the editor keeps its formatting.
//!
//! Bold uses [`theme::semibold`](crate::theme::semibold) and italic the
//! italic face of [`theme::font`](crate::theme::font), so the app must
//! load an italic face of its font for italic text to slant.
//!
//! ```no_run
//! use iced::Element;
//! use iced_cube::forms::rich_text_editor::{self, Action, Content, rich_text_editor};
//!
//! #[derive(Debug, Clone)]
//! enum Message {
//!     Edit(Action),
//! }
//!
//! struct Compose {
//!     body: Content,
//! }
//!
//! impl Compose {
//!     fn update(&mut self, message: Message) {
//!         let Message::Edit(action) = message;
//!         self.body.perform(action);
//!     }
//!
//!     fn view(&self) -> Element<'_, Message> {
//!         rich_text_editor(&self.body)
//!             .placeholder("Write your message")
//!             .on_action(Message::Edit)
//!             .into()
//!     }
//!
//!     fn send(&self) -> (String, String) {
//!         (self.body.html(), self.body.plain_text())
//!     }
//! }
//! ```

mod content;
pub mod document;
pub mod html;
mod layout;
pub mod markdown;
pub mod plain;
mod snapshot;
mod widget;

use std::fmt;

use iced::widget::Id;
use iced::widget::text_input;
use iced::{Element, Length, Padding};

pub use crate::editing::{Shortcut, Shortcuts};
pub use content::{Action, Content, Edit, Format, Formatting, Motion};
pub use document::{
    Block, BlockKind, Document, Mark, Position, Run, Selection, Size, Style, normalise_link,
};

use crate::keys::Keymap;
use crate::primitives::input;
use crate::theme::{Tokens, space, text_size};

/// Minimum height while the height is [`Length::Shrink`], roughly four lines.
pub const MIN_HEIGHT: f32 = 96.0;

/// The default shortcuts: undo, redo, word deletion and Escape as in
/// [`input::default_keymap`], plus the formatting chords. Mod is Cmd on
/// macOS and Ctrl elsewhere.
///
/// | Keys | Shortcut |
/// | --- | --- |
/// | `Mod+Z` | [`Shortcut::Undo`] |
/// | `Mod+Shift+Z`, `Mod+Y` | [`Shortcut::Redo`] |
/// | `Ctrl+Backspace` | [`Shortcut::DeleteWordBackward`] |
/// | `Ctrl+Delete` | [`Shortcut::DeleteWordForward`] |
/// | `Escape` | [`Shortcut::EscapeUnfocus`] |
/// | `Mod+B` | [`Shortcut::Bold`] |
/// | `Mod+I` | [`Shortcut::Italic`] |
/// | `Mod+U` | [`Shortcut::Underline`] |
/// | `Mod+Shift+X` | [`Shortcut::Strikethrough`] |
/// | `Mod+Shift+8` | [`Shortcut::BulletedList`] |
/// | `Mod+Shift+7` | [`Shortcut::NumberedList`] |
/// | `Mod+K` | [`Shortcut::Link`] |
/// | `Mod+\` | [`Shortcut::ClearFormatting`] |
pub fn default_keymap() -> Keymap<Shortcut> {
    crate::editing::formatting_keymap()
}

/// The [`Action`] a shortcut sends, or `None` for Escape, which the editor
/// handles itself.
pub fn shortcut_action(shortcut: Shortcut) -> Option<Action> {
    Some(match shortcut {
        Shortcut::Undo => Action::Undo,
        Shortcut::Redo => Action::Redo,
        Shortcut::DeleteWordBackward => Action::Edit(Edit::DeleteWordBackward),
        Shortcut::DeleteWordForward => Action::Edit(Edit::DeleteWordForward),
        Shortcut::EscapeUnfocus => return None,
        Shortcut::Bold => Action::Format(Format::Toggle(Mark::Bold)),
        Shortcut::Italic => Action::Format(Format::Toggle(Mark::Italic)),
        Shortcut::Underline => Action::Format(Format::Toggle(Mark::Underline)),
        Shortcut::Strikethrough => Action::Format(Format::Toggle(Mark::Strikethrough)),
        Shortcut::BulletedList => Action::Format(Format::Block(BlockKind::Bullet)),
        Shortcut::NumberedList => Action::Format(Format::Block(BlockKind::Numbered)),
        Shortcut::Link => Action::RequestLink,
        Shortcut::ClearFormatting => Action::Format(Format::Clear),
    })
}

/// A rich text editor builder. Convert it into an [`Element`] to render.
///
/// An editor without an `on_action` message is rendered disabled, unless it
/// is [read only](RichTextEditor::read_only).
pub struct RichTextEditor<'a, Message> {
    content: &'a Content,
    placeholder: Option<String>,
    id: Option<Id>,
    on_action: Option<Box<dyn Fn(Action) -> Message + 'a>>,
    on_link: Option<Box<dyn Fn(String) -> Message + 'a>>,
    invalid: bool,
    read_only: bool,
    width: Length,
    height: Length,
    min_height: Option<f32>,
    max_height: f32,
    text_size: f32,
    padding: Option<Padding>,
    shortcuts: Shortcuts,
    keymap: Keymap<Shortcut>,
}

/// Creates a rich text editor for `content`.
pub fn rich_text_editor<'a, Message>(content: &'a Content) -> RichTextEditor<'a, Message> {
    RichTextEditor {
        content,
        placeholder: None,
        id: None,
        on_action: None,
        on_link: None,
        invalid: false,
        read_only: false,
        width: Length::Fill,
        height: Length::Shrink,
        min_height: None,
        max_height: f32::INFINITY,
        text_size: text_size::SM,
        padding: None,
        shortcuts: Shortcuts::all(),
        keymap: default_keymap(),
    }
}

impl<'a, Message> RichTextEditor<'a, Message> {
    /// Text shown while the document is empty.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Sets the widget id, used to focus the editor or find it in tests.
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the message for every action. Without it the editor is disabled.
    pub fn on_action(mut self, on_action: impl Fn(Action) -> Message + 'a) -> Self {
        self.on_action = Some(Box::new(on_action));
        self
    }

    pub fn on_action_maybe(mut self, on_action: Option<impl Fn(Action) -> Message + 'a>) -> Self {
        self.on_action = on_action.map(|f| Box::new(f) as Box<dyn Fn(Action) -> Message + 'a>);
        self
    }

    /// Sets the message for a link clicked with Ctrl, or Cmd on macOS, held,
    /// or with a plain click when the editor is read only. It carries the
    /// address; opening it is up to the app.
    pub fn on_link(mut self, on_link: impl Fn(String) -> Message + 'a) -> Self {
        self.on_link = Some(Box::new(on_link));
        self
    }

    /// Shows the content as formatted text rather than a field: no border,
    /// background or padding, the height of the text, and full-strength
    /// colours. Nothing can be typed or changed and it takes no keyboard
    /// focus, so no [`on_action`](Self::on_action) is needed. A plain click
    /// on a link sends [`on_link`](Self::on_link).
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// Marks the value as invalid, drawing a destructive border.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Overrides the width. Editors fill the available width by default.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// Sets the height. The default shrinks to the content and grows as
    /// lines are added, from [`MIN_HEIGHT`] (none when read only) up to the
    /// maximum height. A fixed or filling height scrolls once the text
    /// overflows.
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }

    /// Sets the starting height used while the height is [`Length::Shrink`].
    pub fn min_height(mut self, min_height: f32) -> Self {
        self.min_height = Some(min_height.max(0.0));
        self
    }

    /// Caps the height while it is [`Length::Shrink`]; longer text scrolls.
    pub fn max_height(mut self, max_height: f32) -> Self {
        self.max_height = max_height.max(0.0);
        self
    }

    /// The size of normal text. Small, large and huge text scale from it.
    pub fn text_size(mut self, size: f32) -> Self {
        self.text_size = size.max(1.0);
        self
    }

    /// Space around the text. A field pads its text; read-only text has
    /// none unless set here.
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.padding = Some(padding.into());
        self
    }

    /// Sets which [`Shortcut`]s the editor handles. All of them by
    /// default; pass [`Shortcuts::none`] to turn them all off. The keys of
    /// a shortcut that is off reach the app, and the editor's own keys,
    /// such as arrows and copy, always work.
    pub fn shortcuts(mut self, shortcuts: Shortcuts) -> Self {
        self.shortcuts = shortcuts;
        self
    }

    /// Replaces the [`default_keymap`], to bind the shortcuts to other keys.
    pub fn keymap(mut self, keymap: Keymap<Shortcut>) -> Self {
        self.keymap = keymap;
        self
    }

    pub fn is_enabled(&self) -> bool {
        self.on_action.is_some()
    }

    pub fn is_read_only(&self) -> bool {
        self.read_only
    }

    /// The starting height: [`MIN_HEIGHT`] for a field, none for read-only
    /// text, unless set.
    fn resolved_min_height(&self) -> f32 {
        match (self.min_height, self.read_only) {
            (Some(min_height), _) => min_height,
            (None, true) => 0.0,
            (None, false) => MIN_HEIGHT,
        }
    }

    /// The padding: a field's, none for read-only text, unless set.
    fn resolved_padding(&self) -> Padding {
        match (self.padding, self.read_only) {
            (Some(padding), _) => padding,
            (None, true) => Padding::ZERO,
            (None, false) => Padding::from([space::SM, space::MD]),
        }
    }
}

impl<Message> fmt::Debug for RichTextEditor<'_, Message> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RichTextEditor")
            .field("placeholder", &self.placeholder)
            .field("id", &self.id)
            .field("enabled", &self.is_enabled())
            .field("read_only", &self.read_only)
            .field("invalid", &self.invalid)
            .field("width", &self.width)
            .field("height", &self.height)
            .field("min_height", &self.resolved_min_height())
            .field("padding", &self.resolved_padding())
            .field("max_height", &self.max_height)
            .field("text_size", &self.text_size)
            .field("shortcuts", &self.shortcuts)
            .finish_non_exhaustive()
    }
}

impl<'a, Message: Clone + 'a> From<RichTextEditor<'a, Message>> for Element<'a, Message> {
    fn from(editor: RichTextEditor<'a, Message>) -> Self {
        Element::new(widget::Editor::new(editor))
    }
}

/// How the editor looks in a status.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Appearance {
    pub field: text_input::Style,
    /// Underlines under links.
    pub link: iced::Color,
    /// Quote bars and the text of quoted lines.
    pub quote: iced::Color,
    pub quote_text: iced::Color,
    pub caret: iced::Color,
    pub scrollbar: iced::Color,
}

/// The editor's look, matching the input's for the field itself.
pub fn style(tokens: &Tokens, status: text_input::Status, invalid: bool) -> Appearance {
    let field = input::style(tokens, status, invalid);
    let disabled = status == text_input::Status::Disabled;
    let fade = |colour| {
        if disabled {
            crate::theme::fade(colour, 0.5)
        } else {
            colour
        }
    };
    Appearance {
        field,
        link: fade(tokens.primary),
        quote: tokens.border,
        quote_text: fade(tokens.muted_foreground),
        caret: tokens.foreground,
        scrollbar: crate::theme::fade(tokens.foreground, 0.25),
    }
}

/// The look of [read-only](RichTextEditor::read_only) text: no border or
/// background, and the colours of an active field at full strength.
pub fn read_only_style(tokens: &Tokens) -> Appearance {
    let active = style(tokens, text_input::Status::Active, false);
    Appearance {
        field: text_input::Style {
            background: iced::Background::Color(iced::Color::TRANSPARENT),
            border: iced::Border::default(),
            ..active.field
        },
        ..active
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys;
    use crate::theme::{dark, light};

    const STATES: [text_input::Status; 4] = [
        text_input::Status::Active,
        text_input::Status::Hovered,
        text_input::Status::Focused { is_hovered: false },
        text_input::Status::Disabled,
    ];

    #[test]
    fn default_builder_fills_shrinks_and_is_disabled() {
        let content = Content::new();
        let editor: RichTextEditor<'_, ()> = rich_text_editor(&content);
        assert_eq!(editor.width, Length::Fill);
        assert_eq!(editor.height, Length::Shrink);
        assert_eq!(editor.resolved_min_height(), MIN_HEIGHT);
        assert_eq!(
            editor.resolved_padding(),
            Padding::from([space::SM, space::MD])
        );
        assert!(!editor.is_read_only());
        assert_eq!(editor.text_size, text_size::SM);
        assert_eq!(editor.shortcuts, Shortcuts::all());
        assert_eq!(editor.keymap, default_keymap());
        assert!(!editor.is_enabled());
        let enabled = rich_text_editor::<Action>(&content).on_action(|action| action);
        assert!(enabled.is_enabled());
        let none: Option<fn(Action) -> Action> = None;
        assert!(!enabled.on_action_maybe(none).is_enabled());
    }

    #[test]
    fn builder_options_clamp() {
        let content = Content::new();
        let editor: RichTextEditor<'_, ()> = rich_text_editor(&content)
            .min_height(-1.0)
            .max_height(-1.0)
            .text_size(0.0)
            .shortcuts(Shortcuts::none());
        assert_eq!(editor.resolved_min_height(), 0.0);
        assert_eq!(editor.max_height, 0.0);
        assert_eq!(editor.text_size, 1.0);
        assert_eq!(editor.shortcuts, Shortcuts::none());
    }

    #[test]
    fn read_only_text_has_no_padding_or_starting_height_unless_set() {
        let content = Content::new();
        let text: RichTextEditor<'_, ()> = rich_text_editor(&content).read_only(true);
        assert!(text.is_read_only());
        assert!(!text.is_enabled());
        assert_eq!(text.resolved_min_height(), 0.0);
        assert_eq!(text.resolved_padding(), Padding::ZERO);
        let set: RichTextEditor<'_, ()> = rich_text_editor(&content)
            .read_only(true)
            .padding(4)
            .min_height(20.0);
        assert_eq!(set.resolved_min_height(), 20.0);
        assert_eq!(set.resolved_padding(), Padding::from(4));
    }

    #[test]
    fn read_only_text_has_no_border_or_background_and_does_not_fade() {
        for theme in [light(), dark()] {
            let tokens = Tokens::of(&theme);
            let look = read_only_style(&tokens);
            let active = style(&tokens, text_input::Status::Active, false);
            assert_eq!(look.field.border.width, 0.0);
            assert_eq!(
                look.field.background,
                iced::Background::Color(iced::Color::TRANSPARENT)
            );
            assert_eq!(look.field.value, active.field.value);
            assert_eq!(look.link, tokens.primary);
            assert_eq!(look.quote_text, tokens.muted_foreground);
            assert_ne!(
                look.link,
                style(&tokens, text_input::Status::Disabled, false).link
            );
        }
    }

    #[test]
    fn every_shortcut_maps_to_an_action_except_escape() {
        for shortcut in <Shortcut as keys::Action>::ALL {
            assert_eq!(
                shortcut_action(*shortcut).is_none(),
                *shortcut == Shortcut::EscapeUnfocus,
                "{shortcut:?}"
            );
        }
        assert_eq!(
            shortcut_action(Shortcut::Bold),
            Some(Action::Format(Format::Toggle(Mark::Bold)))
        );
        assert_eq!(shortcut_action(Shortcut::Link), Some(Action::RequestLink));
    }

    #[test]
    fn the_keymap_can_be_overridden_and_unbound() {
        use crate::keys::Chord;
        let keymap = default_keymap()
            .unbind_action(&Shortcut::Link)
            .bind(Chord::character('l').command(), Shortcut::Link);
        let chord = Chord::character('k').command();
        assert_eq!(keymap.resolve(chord.key(), chord.modifiers()), None);
        let chord = Chord::character('l').command();
        assert_eq!(
            keymap.resolve(chord.key(), chord.modifiers()),
            Some(Shortcut::Link)
        );
    }

    #[test]
    fn style_matches_the_input_and_fades_when_disabled() {
        for theme in [light(), dark()] {
            let tokens = Tokens::of(&theme);
            for status in STATES {
                for invalid in [false, true] {
                    let style = style(&tokens, status, invalid);
                    assert_eq!(style.field, input::style(&tokens, status, invalid));
                }
            }
            let active = style(&tokens, text_input::Status::Active, false);
            let disabled = style(&tokens, text_input::Status::Disabled, false);
            assert_ne!(active.link, disabled.link);
            assert_eq!(active.link, tokens.primary);
        }
    }
}
