---
id: TASK-372
title: >-
  Plugin: the output depends on the host's flush-to-zero mode (sub-1e-16 on the
  909 bus)
status: To Do
assignee: []
created_date: '2026-12-04T08:57:00Z'
labels:
  - player
  - engine
dependencies: []
references:
  - docs/plugin.md
priority: low
type: spike
ordinal: 337700
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: task-366 compared REAPER renders of the VST3 and the AU of the same project (docs/plugin.md section 15.2). They are identical except the 909 output bus (and anything fed from it): where the VST3 render has 0.0, the AU render has values below 5.5e-17, a quarter of them denormal. REAPER 7.86 runs the VST3 with flush-to-zero (FTZ/DAZ) and the AU without; the 909's bus decays into the denormal range, and the plugin leaves the floating-point mode to the host (nice-plug's unsafe_flush_denormals feature is off). So the plugin's output depends on the host's FP mode, below 1e-16 in this case; the Mix (int16 steps) was identical.

What to find out:
- Which engine paths reach denormals (the 909 voice tails, the filters) and whether the original (x87, denormals kept) differs from orb in them; whether orb-cli's renders (no FTZ) match the reference corpus there (they do: the corpus is EQUAL, so the standalone path is the reference behavior).
- Whether the plugin should pin the mode in process (save, clear FTZ/DAZ, restore) so every host gives the standalone's result, and what it costs (denormal arithmetic is slow on x86_64).

Not a defect seen by a user; low priority.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The engine paths that reach denormals in the plugin are listed with their addresses or orb functions
- [ ] #2 A recommendation (pin the FP mode in process or leave it to the host) is recorded, as a Decide task if it changes behavior
<!-- AC:END -->
