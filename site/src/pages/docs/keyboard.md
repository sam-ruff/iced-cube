---
layout: ../../layouts/Guide.astro
title: Keyboard shortcuts
description: Default shortcuts for interactive components, and how to change them with a keymap.
---

Interactive components such as [Tabs](../components/tabs/), [Slider](../components/slider/) and [Toast](../components/toast/) come with default keyboard shortcuts. Each component page lists its defaults under Keyboard.

Each component has an `Action` enum and a `default_keymap()`, a `Keymap<Action>` from chords to actions. `keymap.resolve_event(&key)` returns the action for a key press, or `None`, and a pure function on the action turns it into the component's own event or value, such as `action.event(&state)` for tabs or `action.apply(value, range, step)` for a slider.

## Where a key press goes

iced has no general focus model, so iced-cube follows one rule: a key press goes to the innermost layer first, and each layer either uses it or passes it on.

- **Open overlays.** An open dropdown menu or context menu, and the list of a combobox or select, resolve their own keymap before anything underneath sees the key. Overlays nest, so Escape in a menu inside a popover closes the menu and leaves the popover open. A popover checks its content first, then closes on the chords bound to its Close action.
- **The focused field or control.** A focused text field keeps the keys it uses, such as letters, arrows, Home and End. A combobox or command list resolves its keymap while its field has focus, so Escape clears the query before anything around it closes. A button, switch, checkbox, radio or toggle with keyboard focus keeps Space and Enter, as do the links and buttons inside a breadcrumb, pagination, chip, status bar, bottom navigation, a multiple-choice toggle group and a [sidebar](../components/sidebar/), and a focused select keeps Space, Enter and Down to open its list. [Tabs](../components/tabs/), a [slider](../components/slider/), a [timeline](../components/timeline/), an [image compare](../components/image-compare/), a single-choice [toggle group](../components/toggle-group/) and each [accordion](../components/accordion/) header resolve their own keymap while they have keyboard focus or were the last thing pressed, and hand the keys back on a press elsewhere or a Tab to another control.
- **An open dialog.** A dialog captures every key press its content leaves, so nothing behind the scrim reacts. Tab and Shift+Tab move focus through the fields and controls inside it. An Escape that only takes focus off a field still dismisses the dialog. Let chosen chords through with `.pass_through([...])`, for example the shortcut that toggles a command palette.
- **Your app.** Whatever is left arrives from `keys::subscription()`, and your app decides which keymap resolves it. This is how toasts and other app-wide shortcuts work, such as `Ctrl+Tab` for tabs from anywhere, and how a closed menu opens from a chord bound to its Open action.

A closed menu claims no keys, so the arrow keys, Enter and Space stay free for the rest of your app. Components that handle keys themselves take a changed keymap through `.keymap(...)`, and that keymap also decides which keys close them: unbind Escape there and Escape no longer closes the component.

The same words mean the same thing everywhere. Highlight moves the highlight to a row, Activate chooses it, Close closes a menu or list, and an overlay the app opens with a flag, such as a popover or dialog, reports that it wants to close through `on_dismiss`.

## Several components on one screen

When components share a screen, the order above decides who gets a key: the innermost open overlay or focused component first, then whatever keymaps your app resolves from `keys::subscription()`. A focused list, tree, data table or log viewer keeps the keys it uses, so app-wide keymaps only see them while nothing has focus.

A few defaults overlap. Each has a simple fix:

- **`Ctrl+Tab` and `Ctrl+Shift+Tab`**: [Tabs](../components/tabs/) and [Document tabs](../components/document-tabs/) both bind them. Tabs only use them while focused or last pressed, and then capture them, so the clash only comes from routing both from `keys::subscription()`. While document tabs are on screen, stop passing key presses to the segmented tabs' `state.key_event` with `tabs::app_keymap()`; their arrow keys still work while they have focus.
- **`PageUp` and `PageDown`**: [Pagination](../components/pagination/) binds them app-wide, while a focused [virtual list](../components/virtual-list/), [data table](../components/data-table/) or [log viewer](../components/log-viewer/) uses them to move a page at a time. The focused component wins, so pagination only turns the page while nothing else has focus. If a table and its pagination sit together and that feels surprising, unbind them from pagination and leave paging to its buttons.
- **Arrow keys, `PageUp`, `PageDown` and single letters**: the [calendar](../components/calendar/) binds the arrows to move the selected day, the page keys to turn the page and `T`, `D`, `W`, `M`, `Y`, `A` and `X` to jump to today and switch view. Its keymap is resolved by your app, so resolve it only while the calendar is the screen the user is on, and unbind the page keys if pagination sits beside it. Tabs, sliders, toggle groups and accordions only take arrows while focused, so they do not clash.
- **`Shift+F10` and `Menu`**: these open a [context menu](../components/context-menu/) from the keyboard. Trees and data tables open their row menu only while they have focus. A context menu your app opens from a chord should be resolved for one target at a time, such as the focused panel. Document tabs leave their menu chord unbound for this reason; bind it only when the tab strip is the only context menu on screen.

## Subscribing to key presses

`keys::subscription()` delivers every key press that no widget captured, so typing in a text input never switches tabs, and nothing reaches it while a dialog is open. A modifier key on its own, such as Alt, arrives only when it is released with nothing else pressed in between, so `Alt+ArrowUp` is one chord and never also a bare Alt. Apps that listen to window events themselves get the same behaviour from `keys::Tracker`.

## A complete example

The tab list resolves its own keys while it has focus. This app also switches tabs from anywhere with `Ctrl+Tab`, `Ctrl+Shift+Tab`, `Ctrl+PageDown` and `Ctrl+PageUp`, and leaves the plain arrow keys alone, since it wants them for something else:

```rust
use iced::keyboard::key::Named;
use iced::widget::{column, text};
use iced::{Element, Subscription};
use iced_cube::keys::{self, Chord, Keymap};
use iced_cube::navigation::tabs::{self, Action, State, app_keymap, tab, tabs};

#[derive(Debug, Clone)]
enum Message {
    Key(keys::Event),
    Tabs(tabs::Event<Page>),
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Page {
    Account,
    Billing,
    Team,
}

struct App {
    tabs: State<Page>,
    keymap: Keymap<Action>,
}

impl Default for App {
    fn default() -> Self {
        // Ctrl+Tab and Ctrl+Shift+Tab, plus two more chords.
        let keymap = app_keymap()
            .bind(Chord::named(Named::PageDown).ctrl(), Action::Next)
            .bind(Chord::named(Named::PageUp).ctrl(), Action::Previous);

        Self {
            tabs: State::new([
                tab(Page::Account, "Account"),
                tab(Page::Billing, "Billing"),
                tab(Page::Team, "Team"),
            ]),
            keymap,
        }
    }
}

impl App {
    fn update(&mut self, message: Message) {
        let event = match message {
            Message::Key(key) => self.tabs.key_event(&self.keymap, &key),
            Message::Tabs(event) => Some(event),
        };
        if let Some(event) = event {
            let _ = self.tabs.update(event);
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let page = match self.tabs.selected() {
            Some(Page::Account) => "Account settings",
            Some(Page::Billing) => "Invoices and payment methods",
            Some(Page::Team) => "People with access",
            None => "",
        };
        column![tabs(&self.tabs).on_event(Message::Tabs), text(page)]
            .spacing(16)
            .padding(24)
            .into()
    }

    fn subscription(&self) -> Subscription<Message> {
        keys::subscription().map(Message::Key)
    }
}

fn main() -> iced::Result {
    iced::application(App::default, App::update, App::view)
        .subscription(App::subscription)
        .run()
}
```

The keymap lives in your app's state, so it can change at runtime, for example from a settings screen. Keymaps are plain values: `bind`, `unbind` and `clear` each return the changed keymap.

## Changing a keymap

- `bind(chord, action)` adds a chord. If the chord already did something, it now does this instead.
- `unbind(&chord)` removes one chord. `unbind_action(&action)` removes every chord for an action.
- `clear()` removes everything, so you can build the keymap from scratch.
- `grouped()` lists the chords for each action, which is handy for a help screen.

When two components you route yourself want the same key, such as the arrow keys for tabs and a slider, decide in `update` which keymap to ask. For example, resolve through the slider's keymap while the slider is the current control, and fall back to the tabs keymap otherwise. Menus, lists and dialogs never need this, because they take their keys before your app sees them.

## Chord syntax

A `Chord` is a key plus the modifiers held with it. Build one in code with `Chord::named(Named::Tab).ctrl()` or `Chord::character('k')`, or parse it from a string, which suits settings files:

```rust
use iced_cube::keys::Chord;

let chord: Chord = "Ctrl+Shift+Tab".parse().expect("valid chord");
assert_eq!(chord.to_string(), "Ctrl+Shift+Tab");
```

- Join modifiers and the key with `+`. Case does not matter, so `ctrl+k` and `Ctrl+K` are the same chord.
- Modifiers are `Ctrl`, `Shift`, `Alt` (or `Option`) and `Cmd` (or `Super` or `Meta`). `Mod` means Cmd on macOS and Ctrl on Linux and Windows, for shortcuts that should feel native on each.
- A key is a single character, such as `K`, `/` or `+`, or a name: `Enter`, `Tab`, `Space`, `Escape`, `Backspace`, `Delete`, `Insert`, `ArrowUp`, `ArrowDown`, `ArrowLeft`, `ArrowRight`, `Home`, `End`, `PageUp`, `PageDown` and `F1` to `F12`. Short forms such as `Esc`, `Up` and `PgDn` also work.
- A chord matches only its exact modifiers: `Ctrl+K` does not fire for `Ctrl+Shift+K`.

Displaying a chord gives the canonical form, with modifiers in the order Ctrl, Alt, Shift, Cmd, which is what the component pages show.

## Built-in widget keys

Some keys are handled inside iced's own widgets rather than through a keymap, such as text editing in [Input](../components/input/) and [Textarea](../components/textarea/). Those are listed on their component pages and cannot be rebound. While one of these widgets has focus it captures the keys it handles, so they never reach `keys::subscription()`. Keys it ignores, such as `Ctrl+Tab`, still do.
