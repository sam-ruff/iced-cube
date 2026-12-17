# AGENTS.md

Guidance for anyone, human or agent, changing this repository.

## Before you start

- If `OTHER.md` exists at the repo root, read it. It holds maintainer-local instructions that are not published.
- If `JOURNAL.md` exists, skim the latest entries to see what previous sessions did. Before finishing a session, add a short entry at the top: date, what was asked, what changed, decisions, open threads.
- `OTHER.md`, `JOURNAL.md` and `iced-component-catalogue.md` are gitignored and must never be committed. The pre-commit hook enforces this.

## What this is

- `crates/iced-cube` is the published library: themeable components for iced 0.14 with Lucide icons.
- `crates/gallery` holds one runnable example ("story") per component variant. It runs natively as a browsable gallery (`cargo run -p gallery`) and compiles to wasm for the live previews on the docs site.
- `site` is the docs site (Astro, TypeScript, Pagefind), deployed to GitHub Pages.

## Commands

```sh
scripts/install-hooks.sh                       # once per clone
cargo fmt --all
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace                         # unit, system and snapshot tests
cargo test -p iced-cube --features icedwright-remote,icedwright-locators   # icedwright annotations
cargo test -p gallery --features icedwright --test semantics               # every story's controls report state, name and focus
scripts/check-features.sh                      # iced-cube with each component feature on its own
RUSTDOCFLAGS="-D warnings" cargo doc -p iced-cube --no-deps   # CI fails on any rustdoc warning
cargo package --locked -p iced-cube            # what crates.io will receive
cargo run -p gallery                           # native gallery
cargo run -p gallery -- button/variants --dark # open one story
scripts/build-wasm.sh                          # wasm previews into site/public/wasm
cd site && npm run dev                         # docs site; PUBLIC_PREVIEW_MODE=mock skips wasm
cd site && npm run test:e2e                    # Playwright, mobile and desktop
```

`.cargo/config.toml` sets `ICED_TEST_BACKEND=tiny-skia` so headless tests and snapshots render on the CPU and match across machines.

## Conventions

- UK English everywhere (colour, behaviour, organise). No emojis. No em dashes.
- Comments only where the code is not obvious. Describe current behaviour, never history.
- Add dependencies with `cargo add` or `npm i <pkg>@latest` so the latest versions are used.
- No `unwrap`/`expect` in library code. Use guard clauses (`let ... else`, early return) to keep nesting shallow.
- Every component has a Cargo feature named after its docs page slug (`scroll-area`, `field`), listed in its group feature (`primitives`, `forms` and so on), which `full` and the defaults enable. Gate the module in the group's `mod.rs`, its re-exports in `lib.rs` and its system test (`#![cfg(feature = "...")]`). A component that uses another enables that feature, and an iced feature or optional dependency only one component needs belongs to that component's feature. `theme`, `icon` and `keys` are always built.
- Conventional commits (`feat(button): ...`, `fix(theme): ...`). The `commit-msg` hook checks the format. While on 0.0.x every releasing commit (`feat`, `fix`, `perf`, `refactor`, and breaking changes) releases a patch. Moving to 0.1.0 is a deliberate change to `.releaserc.json`.
- Published text (README, rustdoc, site, commit messages) must not mention other UI libraries by name.
- Never use iced's generic font families (`Font::DEFAULT` with a changed weight, `Font::MONOSPACE`) in components or stories. They resolve to whatever the system has, so snapshots differ between machines and wasm previews miss glyphs. Use `theme::font()` or `theme::semibold()`, which follow the font the app registers with `theme::set_font`.

## Component API

- One module per component under the catalogue's groups: `primitives`, `forms`, `overlay`, `navigation`, `data`, `layout`, `feedback`, `application`. Re-export the constructor from the group's `mod.rs`.
- Constructors are lowercase functions that mirror iced (`button("Save")`, `badge("New")`) returning a builder. Builders convert into `iced::Element<'a, Message>` with `From`.
- Visual options are enums (`Variant`, `Size`) with `Default` and an `ALL` constant so tests and stories can iterate them.
- Colours only come from `theme::Tokens::of(theme)`. Never hard-code a colour in a component. Put the style resolution in a pure `pub fn style(tokens, variant, status) -> Style` (or similar) so it can be unit-tested without a renderer.
- Stateful components (tabs, accordion, tree, table, command palette and so on) expose a plain `State` struct with a pure `update(&mut self, Event) -> Option<Output>`. The view reads `&State`. The app owns the state and routes messages; components never hide state behind interior mutability.
- A component without a message renders disabled, as iced's own widgets do.
- A component never reads the clock or the system time zone on its own. The current time and today's date are passed in (the calendar's `State::new(today)` and `Event::Tick(now)`, the scheduler's `poll(&entries, now)`), and only a subscription such as `schedule::clock()` reads the real time. Stories pass a fixed date so snapshots do not change from day to day, and tests never wait.
- Colours reach components only through `Tokens`. `theme::Config` builds the light, dark and custom themes; it writes secondary into the extended palette's `secondary.base`, accent into `secondary.weak` and border into `background.strong`, and `Tokens::of` reads them from there.
- The library makes no network calls. If that ever changes, the call goes behind a trait with `mockall` tests.

## Keyboard shortcuts

iced has no general focus model, so there is one rule: a key press goes to the innermost layer first, and each layer uses it or passes it on.

- Open overlays resolve their own keymap first, innermost first: menus, context menus and the combobox and select lists. A popover checks its content, then closes on its keymap's Close chords. A closed menu claims no keys.
- A focused text field keeps the keys it uses. Combobox and command resolve their keymap while their field has focus.
- Tabs, slider, timeline, image compare, single-choice toggle groups and accordion headers resolve their `.keymap(...)` while they have keyboard focus or were the last thing pressed, through `focus::Scope` (and `focus::keyed` for a component built from other widgets). A press elsewhere or focus moving away hands the keys back. Use the same for any new component whose keys would clash when several share a screen.
- An open dialog captures every key its content leaves, except chords passed through with `.pass_through(...)`.
- Whatever is left reaches `keys::subscription()`, and the app resolves it through a component's `Keymap` (toast, opening a closed menu, `Ctrl+Tab` for tabs from anywhere through `tabs::State::key_event` and `tabs::app_keymap()`, expanding or collapsing every accordion section through `accordion::State::key_events` and `accordion::app_keymap()`).
- Overlays are built on `overlay::anchored`: content first, one `on_dismiss` sent once, outside clicks captured unless the panel passes them through (Popover does, and a select built with `.pass_through(true)`), Escape read from the component's keymap. Menus and lists draw rows with `overlay::menu` and float on the `Tokens::popover` surface.
- Every stateful overlay takes `.keymap(...)`. Use the shared words: Highlight, Activate and Close for events and actions, and `on_dismiss` for overlays the app opens with a flag.

When adding one:

- Every interactive component has an `Action` enum implementing `keys::Action` (`ALL`, `defaults`, `name`, `description`) and a `pub fn default_keymap() -> Keymap<Action>`, documented with a table of its chords.
- Each action maps to the component's existing events or values through a pure function (`action.event(&state)`, `action.events(&state)`, `action.apply(...)`). Unit-test the defaults, an override, unbinding and the mapping.
- Pick defaults that follow common desktop conventions, build chords with `Chord::named(...)` rather than parsing strings, and add the component's slug to `gallery::keymaps::all()` so the docs page shows the table.
- Give the component a keymap-driven story. Stories with subscriptions opt in with `subscription: true`.

Text fields:

- Every editable text widget, and every component that embeds one (a search, filter or value field), exposes its editing shortcuts as `.shortcuts(Shortcuts)`, taking the `input::Shortcuts` set of `input::Shortcut`s. It defaults to `Shortcuts::all()`, `Shortcuts::none()` turns every one off, and `.without(...)` turns off one, without touching any keymap. A shortcut that is off is left to the app.
- Build the field with `input(...)`, or wrap an iced field with `input::with_shortcuts`, so it gets the shared undo history and key handling. Corrections such as dropping the text of Ctrl or Cmd chords are not shortcuts and stay on whatever the set.

## Subscriptions and channels

Anything fed from outside the UI thread (toasts, log viewers, status indicators, streaming lists, async search) uses channels. Nothing shares `Arc<Mutex<_>>` or atomics with worker threads.

- The component provides a `subscription()` built with `Subscription::run` or `Subscription::run_with(id, builder)`. The id must be stable and hashable so iced does not restart the stream on every call.
- The subscription creates the channel itself and owns the receiver. Its first item is `Event::Ready(Sender)`. The app stores the sender and hands clones to producers (threads, tokio tasks, callbacks).
- Channels are bounded (`futures::channel::mpsc::channel(n)`) so a fast producer gets backpressure. Receivers drain what is ready in batches (`ready_chunks`) so a burst does not cause one re-render per item.
- Timers are only subscribed while needed. For example, toasts use `time::every` only while at least one toast is visible; otherwise return `Subscription::none()`.
- The gallery's `bridge` module is a small working example: the browser's `message` listener owns the sender, the subscription owns the receiver.
- Every streaming component gets a story with a simulated producer, so the pattern is visible on its docs page.

## Tests (definition of done)

A component is not done until all of these exist and pass:

- **Unit tests** next to the code: builder defaults, every `Variant`/`Size`, style resolution in light and dark and in every status (hovered, pressed, disabled, focused), `State::update` transitions, bounds and edge cases (empty, disabled, overflow, min/max), channel batching where relevant.
- **System tests** in `crates/iced-cube/tests/<component>.rs` using `iced_test::simulator`: click, type and key sequences, asserting on the emitted messages and on what is rendered (`ui.find`). Overlays: open, close, dismiss.
- **Stories** in `crates/gallery/src/stories/<component>/`, registered in `stories/mod.rs`. Each story file is shown verbatim on the site, so write it as clean example code: `Message`, a `Default` `Example`, `update`, `view`. Optional settings after `file`, in order: `height: <px>` (default 280; about 160-200 for a single row, 320-360 for toasts and overlays), `subscription: true`, `task: true` (an `update` that returns `Task<Message>`, for clipboard writes and the like), `theme: true` (a story `theme(&self) -> Option<Theme>` that replaces the gallery theme) and `edge: true` (no gallery padding, so a full-window layer such as a dialog scrim fills the preview; the snapshot size stays the same). Previews are centred, so a story whose text changes with state (such as "Selected: X") needs a fixed width, or the whole example shifts sideways when the text changes.
- **Snapshots**: `cargo test -p gallery --test snapshots` writes PNGs for new stories on first run, 720 pixels wide at the story's height. Look at them before committing. To accept an intentional change, delete the old PNGs and rerun.
- **Browser tests** that drive a live preview open the page with `visit` from `site/tests/e2e/support/preview.ts` and wait with `handled(frame)`, which sends the preview a ping and returns the story's state once everything before it is handled and drawn. Compare those states, or take a picture only after `handled`. Never sleep, and never wait for a picture to stop changing. Tests are not retried.
- **Mobile check**: previews are narrower than the 720px snapshot on a phone, so check every new or changed story live at 360 and 390 CSS px in light and dark. Use Chromium with a real scale factor (`--force-device-scale-factor=2.625`, `--window-size=390,900` and Playwright's `viewport: null`, or the viewport overrides the window). Playwright's `deviceScaleFactor` emulation renders wasm previews oversized, so it proves nothing. Wait a couple of seconds after a preview goes live before capturing, and serve the site on a free port. A story may grow taller on a phone (the frame follows it) as long as its desktop height is unchanged. Nothing may clip, overflow its container or run off the edge. Labels in pills, buttons, tabs and badges never wrap inside themselves (`text::Wrapping::None`, sized to content). Rows of cards or buttons wrap onto new lines (`row![].wrap()`) or use fluid widths, rather than fixed widths that overflow. Only body text wraps. Fix a problem in the component when it is the component's fault, and test it with `iced_test` in a narrow container.
- **Independent UX review**: once a batch of new or changed components is done, start a separate review agent that did not build them, with fresh context, to review the whole library, not just the new parts. The agent that wrote the code never reviews its own work. The review covers:
  - Visual consistency in light and dark: surfaces, borders, radii, row heights, type, icons, and the hover, disabled and destructive states.
  - Composition: menus inside dialogs, lists inside popovers, and toolbars mixing buttons and icon buttons, including click-outside and Escape order when overlays nest.
  - Keyboard: conflicting default keymaps when several components are on screen.
  - API naming consistency.
  - The docs pages at desktop and mobile widths, including the live demo.
  
  The review agent reports prioritised findings with evidence (file:line or screenshots) and makes no changes. Fix the findings, or record why one is not fixed, before release. Do the mobile check the same way, with its own agent.
- **Docs page**: `site/src/content/components/<slug>.md` (format below). The coverage test fails if a component has stories but no page, or a page references a missing story.

## Docs pages

`site/src/content/components/<slug>.md`:

```md
---
title: Button
description: One sentence on what it is for.
group: Actions               # Actions | Forms | Layout | Navigation | Overlays | Data | Feedback | Application
order: 1                     # position within the group
module: primitives::button
imports: |                   # optional, the use lines a reader needs; defaults to the module path
  use iced_cube::button;
  use iced_cube::primitives::button::{Size, Variant};
keywords: [cta]              # optional, other names people search for
related: [tooltip]           # optional, slugs shown under "See also"
hero: button/variants        # story shown at the top, with its title and description as a caption
stories: [button/variants, button/sizes]
api:
  - name: "button(label)"
    description: "Creates a text button."
keyboard:                    # optional, only for keys built into iced widgets
  - keys: "Enter"
    action: "Emits the on_submit message."
---

Short usage notes in markdown. Code examples come from the stories, not from here.
```

Component keymaps are exported from Rust to `site/src/generated/keymaps.json` by `npm run prepare-data` and rendered on the page automatically, so never copy them into `keyboard:`. Stories whose component is `theme` or `showcase` are exempt from the component-page coverage check: theme stories are embedded in the Theming guide and the showcase on the landing page. Guides that need live previews are MDX files (`theming.mdx`) that import `Preview`; the Markdown build replaces each `<Preview id="..." />` with that story's code.

## Markdown docs for AI agents

The site also publishes the whole documentation as plain, unstyled Markdown for AI agents and other tools, following the llms.txt convention:

- `/llms.txt`: an index linking every page's Markdown version.
- `/llms-full.txt`: every page in one file.
- `/docs/<guide>.md` and `/docs/components/<slug>.md`: one file per page. Component pages list the imports, usage notes, each example as its full Rust source (no previews), the API table, keyboard shortcuts and related pages.

These are generated at build time by `site/src/lib/markdown.ts` from the same sources as the HTML: guide Markdown, component frontmatter, story files and the Rust keymaps. So keep them working rather than editing output:

- New guides must be added to `guides` in `site/src/lib/nav.ts`, or they will be missing from the Markdown version.
- Write guide links as relative links (`../components/tabs/`), so they convert to `.md` links.
- Any new component page field that carries meaning (not styling) must also be rendered in `componentBody` in `markdown.ts`.
- Keep the one-sentence link in the Introduction guide.
- `site/tests/e2e/markdown.spec.ts` checks that every page has a Markdown version and that no HTML leaks in.

## CI and releases

- CI runs on self-hosted runners only. Never switch a job to a GitHub-hosted runner. Every job that can run on a pull request must keep the same-repository guard so forks never reach the runners.
- Since 17 December 2026 every job runs on GitHub's runners (`ubuntu-latest`, `windows-latest`), at the owner's request, while the self-hosted pool is not picking jobs up. This is temporary. Put the self-hosted labels back when the pool returns: `[self-hosted, avx, large]` for `Rust (Linux)`, `[self-hosted, Windows, X64]` for Windows and `[self-hosted, sophie]` for the rest.
- Releases are cut by semantic-release from `main` after CI passes, and publish to crates.io through trusted publishing. Do not bump versions by hand.
