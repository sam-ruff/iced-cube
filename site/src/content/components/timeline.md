---
title: Timeline
description: A track of steps coloured by outcome, with a playhead the reader scrubs and lanes for work that spans several steps.
group: Data
order: 7
module: data::timeline
imports: |
  use iced_cube::data::timeline::{self, Action, Span, Timing, Tone, lane};
  use std::time::Duration;
keywords: [scrubber, playhead, steps, trace, history, gantt, lanes]
related: [slider, image-compare]
hero: timeline/default
stories: [timeline/default, timeline/hover, timeline/timed, timeline/gaps, timeline/lanes, timeline/keyboard, timeline/disabled]
api:
  - name: "timeline(steps, current)"
    description: "Creates a timeline with one Tone per step and the current step selected. The current step is clamped to the steps. It renders disabled until it has a message."
  - name: ".on_select(f)"
    description: "Sets the message sent with the step under the pointer while pressing or dragging. The current step is never sent again."
  - name: ".on_hover(f)"
    description: "Sets the message sent with Some(step) as the pointer moves onto another step, and None once it leaves the timeline. Hovering never selects, nothing is sent during a drag, and it works without on_select too, for a read-only timeline. The step under the pointer gets a faint outline."
  - name: ".times(durations)"
    description: "Places each step by when it began, such as its offset from the start of a run, instead of evenly. Time runs evenly along the track; only steps too close to pick, such as several at one moment, are nudged a little apart. Steps past the last time take that time."
  - name: ".end(duration)"
    description: "When the last step finished, so the track runs on past it. Only used with times."
  - name: ".compress_gaps(duration)"
    description: "Draws every gap between timed steps longer than the duration as if it lasted that long, with a // mark on the rail and a gap in the lane bars and spans. Ruler marks skip the hidden time, and each Break reports how much it hides."
  - name: ".ruler(bool)"
    description: "Adds a row of labelled marks below the track and lanes: round times for a timed timeline, step numbers for an even one. Labels thin out to stay readable on a narrow track."
  - name: ".ruler_format(f)"
    description: "Replaces the ruler's time labels, which by default read like 250 ms, 1.5 s or 2:05 depending on the length of the track."
  - name: "Timing::new(times, end, compress)"
    description: "The pure layout behind times: positions(), breaks(), place(time), nearest(fraction), interval(width) and marks(width), each from 0 at the start of the track to 1 at its end."
  - name: ".lane(lane(label, spans)) / .lanes(iter)"
    description: "Adds labelled rows below the track. Each Span covers a range of steps, inclusive, with its own tone."
  - name: "Span::new(start, end).tone(tone)"
    description: "A run of steps in a lane. The ends may be given in either order."
  - name: ".label_width(px)"
    description: "Width of the lane labels, 96 by default. Only used when there are lanes."
  - name: ".label(text)"
    description: "The name tests and assistive tools know it by, Timeline by default. Under the icedwright feature the timeline is a slider whose value is the current step's index, from 0 to the last."
  - name: ".width(length)"
    description: "Overrides the width. Timelines fill the available width by default, and are as tall as their track and lanes."
  - name: "timeline::default_keymap()"
    description: "The default shortcuts as a Keymap<Action>. Bind, unbind or clear chords to change them."
  - name: ".keymap(keymap)"
    description: "Replaces the default keymap the timeline resolves keys with while it has focus or was last pressed."
  - name: "action.apply(current, count)"
    description: "The step after an Action (Previous, Next, PageBack, PageForward, First or Last), kept within the steps. Send it through your on_select message."
  - name: "timeline::index_at(x, width, count) / position_of(index, width, count)"
    description: "The pure geometry behind an evenly spread track: the step nearest a point, and where a step sits. Timing does the same for a timed one."
---

Tones are the theme's shared `Tone`, the same one calendar entries and image compare outlines use: neutral steps use the muted foreground, and primary, success, warning and destructive steps use the matching theme colours, drawn a little taller so they stand out in a long run.

Steps are spread evenly across the track by default, so a timeline with thousands of steps still fits, though individual ticks merge. Pair it with a list of the steps when the reader needs to pick one exactly.

Give each step a time with `.times(...)` when how long things took matters, such as a recorded session. A run that sat idle for minutes would squeeze everything else into the edges, so `.compress_gaps(...)` shortens each long wait and marks it with a break. The current step's tone shows inside the playhead, so a failure is never hidden by the selection.

Use `.on_hover(...)` to preview a step, such as its screenshot, while the pointer moves along the track. Clear the preview when the message carries `None`.

Shortcuts act only while the timeline has keyboard focus (Tab reaches it and draws a ring) or was the last thing pressed, so several on one screen never fight over the arrow keys. A press anywhere else hands the keys back.

In tests, the timeline reports itself as a slider whose value is always the current step's index, however the steps are placed. Its bounds run from the first tick to the last, so setting a value by dragging to where it maps evenly along them lands on that step when the steps sit evenly. Steps placed by time are spread unevenly, so pick one of those by pressing its tick, at its place in `Timing::positions()`, or with the keys.
