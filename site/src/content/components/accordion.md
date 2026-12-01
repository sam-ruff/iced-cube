---
title: Accordion
description: Stacked sections that expand and collapse under their headers.
group: Layout
order: 5
module: layout::accordion
imports: |
  use iced_cube::layout::accordion::{self, Mode, accordion};
keywords: [collapsible, disclosure]
related: [tabs, card]
hero: accordion/single
stories: [accordion/single, accordion/multiple, accordion/keyboard]
api:
  - name: "State::new(Mode)"
    description: "Starts with every section closed. Single keeps at most one open; Multiple opens each independently."
  - name: ".with_open(id)"
    description: "Starts with a section open."
  - name: "state.update(Event)"
    description: "Toggle(id), Open(id) or Close(id). Returns Opened(id) or Closed(id) when something changed."
  - name: "state.is_open(id) / state.open()"
    description: "Checks one section, or lists the open ones in the order they opened."
  - name: "state.set_mode(Mode)"
    description: "Switches mode. Going to Single keeps only the first open section."
  - name: "accordion(&state)"
    description: "Renders the sections. Headers render disabled until .on_event is set."
  - name: ".item(id, title, content)"
    description: "Adds a section. Closed sections are not laid out or drawn, but their content is still built on every view, so check state.is_open(id) first if it is expensive."
  - name: "state.mode()"
    description: "The current Mode."
  - name: ".on_event(f)"
    description: "Maps accordion events to your message."
  - name: "accordion::default_keymap()"
    description: "The default shortcuts as a Keymap<Action>. Bind, unbind or clear chords to change them."
  - name: ".keymap(keymap)"
    description: "Replaces the default keymap the headers resolve keys with while one has focus or was last pressed."
  - name: "accordion::app_keymap()"
    description: "The shortcuts that work from anywhere: Ctrl+Shift+ArrowDown expands and Ctrl+Shift+ArrowUp collapses every section."
  - name: "state.key_events(&keymap, &sections, &key)"
    description: "Turns a key press from keys::subscription() into events through a keymap, usually app_keymap(), given every section id in display order. Keys a focused header uses never reach the subscription."
  - name: "action.events(&state, &sections)"
    description: "The events for a resolved Action, given every section id in display order. Pass each one to state.update. Toggle gives none here, since it needs a header."
  - name: "action.header_events(&state, &sections, id)"
    description: "The same for an Action a header resolved: Toggle opens or closes that header's section."
---

Use an accordion to shorten long pages such as FAQs or settings, where people only need one or two sections at a time. The chevron points down while a section is closed and up while it is open.

Semibold headings separate each section from its muted body text. Content inherits the muted colour by default; text and controls with their own styles keep those colours.

Clicking the header of an open section closes it in both modes.

Each header is a stop for Tab, and Enter or Space opens or closes the focused one. Up and Down move focus to the next or previous header, wrapping round, and Home and End to the first or last; fields and buttons inside an open section are left to Tab. Shortcuts act only while a header has keyboard focus or was the last thing pressed, so the arrow keys stay with scrolling content, fields inside a section and other controls the rest of the time. To expand and collapse every section from anywhere, pass key presses to `state.key_events` with `accordion::app_keymap()`.

The state does not know which sections exist, so keyboard actions take the section ids in display order. `Next` and `Previous` move the most recently opened section along that list and have no default chords, and `ExpandAll` only applies in Multiple mode.
