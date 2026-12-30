---
id: TASK-395
title: 'Audio Unit: checks left for the first CI and release run'
status: To Do
assignee:
  - '@pingw33n'
created_date: '2026-12-30T12:56:00Z'
updated_date: '2026-12-30T15:12:00Z'
labels:
  - player
  - tools
milestone: m-3
dependencies: []
references:
  - docs/plugin.md
  - .github/workflows/release.yml
priority: medium
type: task
ordinal: 354800
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: the Audio Units (tasks 366 and 393) are done and checked by the user in Logic Pro, but these could not be checked before the push or were not reported on. The user looks at them with the next release.

- ci.yml's job `Audio Units and auval` runs for the first time after the push of the merge.
- release.yml builds the arm64 component on an Intel Mac (docs/plugin.md 15.3, "The other architecture"). The same path was tried only the other way round (x86_64 on Apple Silicon), so the next release run is its first.
- Logic Pro: the four effect plugins, saving and reopening a project, and a bounce were not reported on separately.
- The plugin installer (.pkg) with the VST3 and the AU was built and unpacked, not installed.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The CI job Audio Units and auval passes on the merge
- [ ] #2 A release run makes the macOS packages of both architectures with the component
- [ ] #3 The arm64 plugin installer installs the VST3 and the AU, and Logic loads the AU
- [ ] #4 The effects, a saved and reopened project and a bounce work in Logic
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-30: ci.yml run 52765364229 on da93134 passed, the job Audio Units and auval too (macos-15-intel, x86_64): five times AU VALIDATION SUCCEEDED.
<!-- SECTION:NOTES:END -->
