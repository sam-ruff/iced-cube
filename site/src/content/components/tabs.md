---
title: Tabs
description: Switches between related views that share one place on screen.
group: Navigation
order: 1
module: navigation::tabs
imports: |
  use iced_cube::navigation::tabs::{self, Variant, tab, tabs};
related: [accordion]
hero: tabs/underline
stories: [tabs/underline, tabs/pills, tabs/keyboard]
api:
  - name: "State::new(tabs)"
    description: "Holds the tabs and selects the first enabled one."
  - name: ".with_selected(id)"
    description: "Starts on a given tab, if it exists and is enabled."
  - name: "tab(id, label)"
    description: "Creates a tab. Add .icon(glyph) or .disabled(true)."
  - name: "state.update(Event)"
    description: "Select(id), Next or Previous. Returns the new id when the selection changed."
  - name: "state.selected() / state.is_selected(id)"
    description: "The selected id, or None when every tab is disabled, and a check for one id."
  - name: "state.tabs()"
    description: "The tabs, in order."
  - name: "state.set_disabled(id, bool)"
    description: "Enables or disables a tab at runtime."
  - name: "tabs(&state)"
    description: "Renders the tab list. Tabs render disabled until .on_event is set."
  - name: ".variant(Variant)"
    description: "Underline or Pills. Defaults to Underline."
  - name: ".width(length)"
    description: "Overrides the width. Underline tabs fill the available width and pills shrink to fit by default."
  - name: ".on_event(f)"
    description: "Maps tab events to your message, such as Message::Tabs."
  - name: "tabs::default_keymap()"
    description: "The default shortcuts as a Keymap<Action>. Bind, unbind or clear chords to change them."
  - name: ".keymap(keymap)"
    description: "Replaces the default keymap the tab list resolves keys with while it has focus or was last pressed."
  - name: "action.event(&state)"
    description: "Turns a resolved Action (Next, Previous, First or Last) into the Event to pass to state.update, for an app that routes some keys itself."
---

The app owns a `tabs::State` and routes events into it, then renders the view for `state.selected()` itself. The tab list is only the switcher, so the content can be anything.

`Next` and `Previous` wrap round at the ends and skip disabled tabs. Shortcuts act only while the tab list has keyboard focus (Tab reaches it and draws a ring) or was the last thing pressed, so they never fight with text inputs or other arrow-driven controls. A press anywhere else, or Tab to another control, hands the keys back.

To switch tabs with `Ctrl+Tab` from anywhere, the app can also subscribe with `keys::subscription()`, resolve each key press through a keymap holding only those chords, and pass `action.event(&state)` to `state.update`. Keys the focused tab list uses never reach the subscription, so nothing switches twice.

[Document tabs](../document-tabs/) also bind `Ctrl+Tab` and `Ctrl+Shift+Tab`. When both are on screen, unbind the chords from one of the keymaps, usually this one, with `tabs::default_keymap().unbind(&Chord::named(Named::Tab).ctrl()).unbind(&Chord::named(Named::Tab).ctrl().shift())`. See [Keyboard shortcuts](../../keyboard/) for other shared keys.

Use the underline variant for page sections and the pills variant for a compact switch between views of the same data.
