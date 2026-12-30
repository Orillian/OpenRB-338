---
id: TASK-393
title: >-
  Audio Unit: outputs silent until unchecked in Output Routing, an AU mark and
  the format in About
status: Done
assignee:
  - '@agent-complex'
created_date: '2026-12-30T11:58:00Z'
updated_date: '2026-12-30T12:57:00Z'
labels:
  - player
  - ui
dependencies:
  - TASK-366
references:
  - docs/plugin.md
priority: high
type: enhancement
ordinal: 353800
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: the user's Logic Pro check of the Audio Unit (task-366, 2026-12-30). Logic Pro plays every output of a multi-output instrument that has no aux channel strip through the instrument's own strip, on top of the Mix (checked: with aux strips on 3-4 to 9-10 and 33-34 the soloed instrument strip still played the 808 and the 909 without its BD, and the 909's BD came back when that aux was set to 11-12; the strip peaked at +16.2 dB, the Mix cannot exceed 0 dB). The plugin's aux outputs are copies of what is in the Mix (task-256, task-300), so in Logic everything sounded two or three times by default.

What (the user, 2026-12-30: "do this change. also add AU text bevel similar to VST3. in help -> about, show which variant it is: 2026.1230.1116 (dev-765756e, AU). standalone version is unchanged"):
- in the Audio Unit only, an aux output is silent while its box in Options > Output Routing is checked;
- the transport shows an engraved "AU" as the VST3 shows "VST3";
- Help > About of a plugin names its format in the version, the standalone's stays as it is.
The VST3's sound, the saved states and the parameter ids do not change. Work on the branch `au`, in one commit with task-366 or its own.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 In the AU an aux output is silent while its Output Routing box is checked and equals the VST3's output when unchecked; the Mix is unchanged (test at 44.1 and 48 kHz)
- [x] #2 The VST3's outputs are unchanged
- [x] #3 The AU's transport shows an engraved AU; Help > About shows (…, AU) and (…, VST3) in the plugins and is unchanged in the standalone
- [x] #4 auval -strict passes for all five; tests, clippy and fmt pass
- [x] #5 The user checks the default level, a routed instrument and a routed drum in Logic
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Branch: au (worktree .claude/worktrees/au), on top of task-366's commit 765756e.
2026-12-30: Core::exclusive_outputs + routing::silence_routed (per engine block, with the bits the block renders with; the echo taps stay), turned on in activate when the API is CLAP (editor::format_of). PluginFormat::Au, part plugin_logo_au, about::version_text(format), routing_window::HEADER_AU, editor_preview --au. Tests: outputs.rs the_audio_units_outputs_are_silent_until_unchecked (44.1 and 48 kHz), routing.rs, about.rs, editor.rs.
At the smallest window (536 x 485) the AU's fourth header line leaves the routing window a few points short: a scroll bar, every box visible.

xtask au kept the first build's CLAP in the component on a rebuild (ninja relinks nothing when only the CLAP changes; found by auval's old version string): the CLAP just built is now copied in before signing.
Checks on daa33ae: cargo test --workspace, clippy native (with orb-plugin/au) and wasm32, fmt clean; auval -strict passes for all five; a small AudioToolbox host (note 36 on channels 1-4, note mode) on the installed component: Mix peak 0.62, the other 26 outputs exactly 0. Open: the user's check in Logic.

2026-12-30, the user's review: the header's first line reworded (VST3 too), 'AU only: ' in orange before the AU line, the columns 132 wide: the window fits 536 x 485 with no scroll bar. The rest 'otherwise good' (outputs in Logic). Automation in Logic: being checked by the user.

2026-12-30, the user in Logic Pro (build 2026.1230.1224, d694ed5): automation 'all looks good'; the lanes show the plugin's values (0-127, On/Off, A1, A2, ...).

Criterion 5, the evidence in Logic: on the build before the change the user routed outputs to aux strips, incl. the 909 BD, and heard them in the main strip too; on the new build (daa33ae) 'otherwise good', and d694ed5 'all looks good'.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The AU's aux outputs are silent while their Output Routing box is checked, so Logic no longer plays them on top of the Mix; the transport shows AU; a plugin's About names its format; cargo xtask au embeds the CLAP it just built. Branch au. Tests: workspace 1568 pass, clippy (native with orb-plugin/au, wasm32), fmt, auval -strict for all five; checked by the user in Logic Pro on 2026-12-30.
<!-- SECTION:FINAL_SUMMARY:END -->
