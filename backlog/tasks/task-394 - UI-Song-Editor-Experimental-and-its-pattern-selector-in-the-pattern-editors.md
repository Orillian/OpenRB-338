---
id: TASK-394
title: >-
  UI: Song Editor (Experimental), and its pattern selector in the pattern
  editors
status: To Do
assignee:
  - '@agent-worker'
created_date: '2026-12-30T12:50:00Z'
labels:
  - ui
milestone: m-3
dependencies: []
references:
  - crates/orb-ui/src/song_editor.rs
  - crates/orb-ui/src/editor_frame.rs
  - crates/orb-ui/src/pattern_editor.rs
  - crates/orb-ui/src/drum_editor.rs
  - docs/ui_spec.md
priority: medium
type: enhancement
ordinal: 353800
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: the user's request of 2026-12-30: "change "Song Editor" in menu and window title to "Song Editor (Experimental)". in pattern editors change pattern selector to the same as song editor uses".

1. The Song Editor's name. crates/orb-ui/src/song_editor.rs: MENU_ITEM ("Song Editor...") becomes "Song Editor (Experimental)..." (the dots stay: every item that opens a window has them) and TITLE becomes "Song Editor (Experimental)". Only the menu item and the window title change: the status line's "Song Editor: ..." texts and the Keyboard Shortcuts window's heading stay. The saved window position (its key in the settings file) and the egui window id must not change with the title.

2. The pattern selector of the pattern editors (the two 303 windows, pattern_editor.rs, and the 808 and 909 windows, drum_editor.rs), in the app, the web page and the plugin. Today it is the bank buttons A B C D (editor_frame::bank_buttons) and a number between two arrows (editor_frame::number_field). It becomes the Song Editor's selector (song_editor.rs pattern_menu): one button with the pattern's name and a triangle, which opens a pop-up of four rows A1..A8 to D1..D8, the current one highlighted; a click selects the pattern and closes the pop-up. The bank buttons, the number and its arrows go. One shared widget in editor_frame.rs, used by all three editors, not a copy.

What stays: choosing a pattern still selects it on the panel (Act::Select, editor_select), as before; the rest of the top row; the window fits the smallest panel and the smallest plugin window.

Code that only the old selector used (bank_buttons, number_field, Number, step_pattern and its re-exports, if nothing else needs them) is removed with its tests. Keyboard shortcuts that select patterns keep working.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The Edit menu says Song Editor (Experimental)... and the window's title Song Editor (Experimental); a saved window position still applies
- [ ] #2 The 303, 808 and 909 pattern editors choose the pattern with the Song Editor's button and pop-up, from one shared widget; the bank buttons, the number and its arrows are gone
- [ ] #3 UI tests cover choosing a pattern of another bank in a 303 and a drum editor; screenshots show both windows and the open pop-up, also at the smallest plugin window
- [ ] #4 docs/ui_spec.md and the Keyboard Shortcuts texts match; cargo test --workspace, clippy (native and wasm32) and fmt pass
<!-- AC:END -->
