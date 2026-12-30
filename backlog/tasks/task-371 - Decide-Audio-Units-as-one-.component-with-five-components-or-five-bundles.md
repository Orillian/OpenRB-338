---
id: TASK-371
title: 'Decide: Audio Units as one .component with five components or five bundles'
status: Done
assignee:
  - '@pingw33n'
created_date: '2026-12-04T08:57:00Z'
updated_date: '2026-12-30T12:57:00Z'
labels:
  - decision
  - player
dependencies: []
references:
  - docs/plugin.md
  - crates/orb-plugin/src/au.rs
priority: low
type: spike
ordinal: 336700
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: task-366 builds the instrument and the four effect plugins as Audio Units (AUv2) with clap-wrapper. The task asked to find out whether one .component bundle with five components or five bundles is simpler; the shape is permanent in practice once released (an installer, the user's Components folder and hosts' caches know the bundle by name), so the user decides. task-366 implemented the recommendation below; nothing else depends on it until the first release with the AUs.

Context (docs/plugin.md section 15):
- The AU codes do not depend on the choice: type, subtype and manufacturer (OpRb; aumu Rb38, aufx RPcf, RDst, RDly, RCmp) identify each plugin either way, so a later change of the bundle shape keeps saved projects loading, as long as the codes and the CLAP ids stay.
- clap-wrapper wraps one CLAP into one component; a multi-plugin CLAP gives one AudioComponents entry per plugin, with the codes from the CLAP's clap.plugin-factory-info-as-auv2 factory (crates/orb-plugin/src/au.rs).

Options:
A. One bundle, OpenRB-338.component, with five AudioComponents and one embedded CLAP (implemented). One cargo build, one CMake target, one install path, one package payload; the same shape as OpenRB-338.vst3 with its five classes. A host that loads one plugin loads the library of all five (as with the VST3).
B. Five bundles (OpenRB-338.component, OpenRB-338 PCF.component, ...). clap-wrapper's single-plugin mode per bundle, but each bundle embeds a CLAP: either five copies of the same 20 MB library (the CLAP filtered to one plugin per bundle by a build flag or five builds), or five separate cdylib builds. A user could remove one effect alone. More build time, five times the package size, five codesign and install steps.

Recommendation: A, as implemented in task-366 (the simpler build and package, as the VST3; removing a single effect is not a need anyone has raised).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The user picks one bundle with five components (A, implemented by task-366) or five bundles (B)
- [x] #2 If B: a task is filed to change xtask, the CMake project and the packaging
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Decided by the user on 2026-12-30: A, one OpenRB-338.component with the five plugins, as task-366 built it. Each architecture keeps its own installer.
<!-- SECTION:FINAL_SUMMARY:END -->
