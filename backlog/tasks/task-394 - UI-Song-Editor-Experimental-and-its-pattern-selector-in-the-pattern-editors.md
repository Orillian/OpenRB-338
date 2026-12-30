---
id: TASK-394
title: >-
  UI: Song Editor (Experimental), and its pattern selector in the pattern
  editors
status: Done
assignee:
  - '@agent-worker'
created_date: '2026-12-30T12:50:00Z'
updated_date: '2026-12-30T13:59:00Z'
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
- [x] #1 The Edit menu says Song Editor (Experimental)... and the window's title Song Editor (Experimental); a saved window position still applies
- [x] #2 The 303, 808 and 909 pattern editors choose the pattern with the Song Editor's button and pop-up, from one shared widget; the bank buttons, the number and its arrows are gone
- [x] #3 UI tests cover choosing a pattern of another bank in a 303 and a drum editor; screenshots show both windows and the open pop-up, also at the smallest plugin window
- [x] #4 docs/ui_spec.md and the Keyboard Shortcuts texts match; cargo test --workspace, clippy (native and wasm32) and fmt pass
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. song_editor.rs: MENU_ITEM and TITLE get (Experimental); window id and settings key unchanged.
2. editor_frame.rs: move pattern_menu there as a shared widget (current pattern in, picked pattern out, caller adds the tooltip); record button and pop-up rects for tests.
3. Use it in song_editor.rs, pattern_editor.rs, drum_editor.rs; remove bank_buttons, number_field, Number, step_pattern (and re-exports, unit tests); keep value_field (Length).
4. Move the UI tests of the bank buttons and arrows to the pop-up; add coverage for Escape, edge placement and the smallest window; screenshots.
5. docs/ui_spec.md and comments; run the checks.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Branch: task-394 (from local main 04ad088).

Implementation: the widget is editor_frame::pattern_menu(ui, pattern, buttons) -> (Response, picked); the caller adds the tooltip ("The pattern to paint" and the Record text in the Song Editor, "The pattern to edit" in the pattern editors). It returns a pick only if another pattern, so choosing the current one does nothing but close (as the old bank button and number did). Removed: bank_buttons, number_field, Number, arrow_in_row, step_pattern with its two re-exports and unit tests. value_field stays (Length). Input::Value* texts of drum_editor now say Length only. The arrows' stepping with stops at A1 and D8 is gone with them.

Side effect: the 303 window is narrower, 495 -> 462 points, and its step columns 24.05 -> 22 (the designed minimum): the old top row set the width. The 808 and 909 windows are unchanged (512 wide, 27 columns). test the_layout_of_the_users_first_review now asks for columns >= 22, was > 22.

Pop-up: egui's Popup closes on Escape and leaves the window; test escape_closes_the_pattern_pop_up_and_not_the_window. Test the_pattern_pop_up_stays_reachable_in_the_smallest_window drags the 303 window toward each corner of a 536x485 screen: all 32 buttons inside, D8 clickable. Keyboard Shortcuts window: no text about the bank buttons or arrows; no change. site/ and web/ have none either.

Screenshots (in /private/tmp/claude-501/s/153111890642/scratchpad/t394): ed303.png, ed808.png, popup303.png, min303.png, min808.png, popup303_min.png (plugin editor_preview, ORB_UI_CONFIG a scratch file), song_title.png (standalone app with a temporary patch in App::screenshot opening the Song Editor, reverted).

Checks: cargo test --workspace 1568 pass, 0 fail, 9 ignored (ORB_CD_ISO not set, so the CD-gated tests skip; no engine change); cargo test -p orb-ui -p orb-plugin 883 pass; clippy --all-targets and clippy wasm32 (orb-web, orb-worklet) clean; cargo +nightly fmt --check clean.

2026-12-30, the user's review: the vertical lines between the top row's groups are gone in the 303, 808 and 909 editors (6 points of space, frame::GROUP_GAP, as the Song Editor's toolbar). Also the pop-up's buttons have a fixed width of 28 points: the wide D shifted row D. By the supervisor; the editors' tests pass (26, 27, 24), screenshots new303.png and new808.png.

Review round 1 (send back): menu.rs's module comment, docs/ui_spec.md's wording and line breaks, the Song Editor's toolbar uses GROUP_GAP too, a test that the pop-up's recorded names equal pattern_name. The pop-up's 28-point buttons apply to the Song Editor's pop-up as well. The branch is on main 2346839. Before these text-level fixes the whole workspace passed with the CD image (see the merge).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Edit menu item and window title are now "Song Editor (Experimental)" (status lines, Keyboard Shortcuts heading, window id and settings keys unchanged, so a saved position still applies). The 303, 808 and 909 pattern editors choose the pattern with the Song Editor's button and pop-up, one shared widget (editor_frame::pattern_menu); the bank buttons, the number and its arrows are gone. The 303 window is 33 points narrower (columns at the designed 22 points). cargo test --workspace 1568 pass, clippy native and wasm32 and nightly fmt clean. Branch task-394.
<!-- SECTION:FINAL_SUMMARY:END -->
