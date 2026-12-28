---
id: TASK-391
title: >-
  CI and release: build the Apple Silicon package and run the macOS checks on
  GitHub's Intel Macs
status: To Do
assignee:
  - '@agent-worker'
created_date: '2026-12-28T14:41:00Z'
labels:
  - tools
  - tests
dependencies: []
references:
  - .github/workflows/release.yml
  - .github/workflows/ci.yml
  - scripts/package.sh
  - scripts/package-dmg.sh
  - docs/building.md
priority: high
type: task
ordinal: 351800
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: since November 2026 GitHub has too few hosted macOS arm64 machines ("The job was not acquired by Runner of type hosted even after multiple attempts"; the job is cancelled after 15 minutes with zero steps). It hits macos-latest and macos-15. CI runs 51148833467, 51353212570 and 51381320591 failed only for this. In release runs the aarch64-apple-darwin package is cancelled, and every DMG, Windows installer and AppImage job is skipped with it, because they need all of `package`. The macos-15-intel machines have been available throughout. The user decided on 2026-12-28 to use them, and not a self-hosted runner (the repository is public, so a fork's pull request could run code on it).

What:
1. release.yml: the `package` and `dmg` jobs of aarch64-apple-darwin run on macos-15-intel, cross-building with the Xcode there (`--target aarch64-apple-darwin`). Check that scripts/package.sh, scripts/package-dmg.sh, the plugin bundler (xtask), the .pkg step and every build.rs work when the host is x86_64 and the target arm64: nothing may start a target binary, bindgen and C/C++/Objective-C builds must get the target arch, and the ad-hoc signature must be made (arm64 macOS refuses unsigned code; the linker may not add one when cross-linking).
2. ci.yml: `clippy and test` and `plugin validators` run on macos-15-intel instead of macos-latest. Look for tests with pinned numbers, pixels or paths that assume arm64, and for the validators' downloads (they must have x86_64 or universal macOS builds). Rename nothing that a branch rule depends on without saying so.
3. release.yml: the intermediate artifacts bin-* and plugins-* have retention-days 1, so "rerun failed jobs" days later fails with "Artifact not found" (run 51543422169, rerun after 4 days). Raise the retention to 7 days.
4. docs/building.md (about lines 704-743 and 1518) and comments: the runners, why Intel, that CI no longer tests on arm64 macOS and that the full tests on the user's Apple Silicon Mac before a merge cover it, and how to go back.

Testing without pushing: on an Apple Silicon Mac an x86_64 host can be imitated with Rosetta (`arch -x86_64`, an x86_64-apple-darwin host toolchain, a separate CARGO_TARGET_DIR). Do not change the user's default toolchain or install Rosetta. The real run on GitHub needs a push, which only the user allows; the supervisor does it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 No job of ci.yml or release.yml uses a macOS arm64 runner label
- [ ] #2 An aarch64-apple-darwin package, DMG and plugin .pkg built by an x86_64 host toolchain contain only arm64 binaries (lipo -archs) with valid ad-hoc signatures (codesign --verify), and orb from it renders a corpus song equal to its reference on the Apple Silicon Mac
- [ ] #3 The workspace tests pass as x86_64-apple-darwin binaries under Rosetta, or each failure is explained and fixed
- [ ] #4 The artifacts that later jobs of release.yml need are kept for 7 days
- [ ] #5 docs/building.md describes the runners, the reason and what is no longer covered
<!-- AC:END -->
