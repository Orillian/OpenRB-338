---
id: TASK-391
title: >-
  CI and release: build the Apple Silicon package and run the macOS checks on
  GitHub's Intel Macs
status: Done
assignee:
  - '@agent-worker'
created_date: '2026-12-28T14:41:00Z'
updated_date: '2026-12-28T15:29:00Z'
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
- [x] #1 No job of ci.yml or release.yml uses a macOS arm64 runner label
- [x] #2 An aarch64-apple-darwin package, DMG and plugin .pkg built by an x86_64 host toolchain contain only arm64 binaries (lipo -archs) with valid ad-hoc signatures (codesign --verify), and orb from it renders a corpus song equal to its reference on the Apple Silicon Mac
- [x] #3 The workspace tests pass as x86_64-apple-darwin binaries under Rosetta, or each failure is explained and fixed
- [x] #4 The artifacts that later jobs of release.yml need are kept for 7 days
- [x] #5 docs/building.md describes the runners, the reason and what is no longer covered
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Scratch x86_64 toolchain (rustup-init x86_64 from static.rust-lang.org, checksum verified) under Rosetta; x86_64 workspace tests and clippy. 2. Read scripts/xtask/build.rs for host-arch assumptions; cross-build the aarch64 package, DMG and pkg with that toolchain; lipo, codesign, render a corpus song natively. 3. Change release.yml (aarch64 package and dmg on macos-15-intel, bin-/plugins- retention 7 days) and ci.yml (macos-15-intel). 4. docs/building.md. 5. Native tests, clippy, fmt, actionlint.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Branch: worktree-agent-aadc33eb7db96a56e (base dc3cfc6).

Setup: x86_64 host toolchain 1.99.1 (rustup-init from static.rust-lang.org/rustup/dist/x86_64-apple-darwin, SHA-256 f97e49b1...0d40 equal to the published one) into a scratch RUSTUP_HOME/CARGO_HOME/CARGO_TARGET_DIR, run under `arch -x86_64`. `uname -m` = x86_64, `rustc -vV` host = x86_64-apple-darwin, all 58 build-script binaries of the package build are x86_64 Mach-O. Scratch toolchain and target folders deleted afterwards.

Changes: release.yml package and dmg of aarch64-apple-darwin on macos-15-intel; bin-*/plugins-* retention 1 -> 7 days; ci.yml macos-latest -> macos-15-intel (both matrices). No script, xtask or build.rs change was needed: build.sh already builds with --target, the bundler takes the arch from --target, cc takes TARGET, ui-art is a host tool, nothing runs a target binary.

Cross package (x86_64 host): scripts/package.sh aarch64-apple-darwin, then (as the dmg job, from bin/ and plugins/) SKIP_BUILD=1 scripts/package-dmg.sh and scripts/package-pkg.sh. Checked natively: 12 Mach-O files in bin/, plugins/, the extracted tar.gz, the app copied from the mounted DMG and the expanded pkg: all `lipo -archs` = arm64, all `codesign --verify --strict` ok (bin/ and tar: adhoc linker-signed; app and vst3: adhoc), the app and the three vst3 bundles pass `codesign --verify --deep --strict`. orb of the DMG app and orb of the tar.gz, run natively: `compare --manifest tests/refs/manifest.json --set diag,app,shipped` 176 of 176 equal each. pluginval (strictness 5) passes natively on the cross-built vst3. Nothing installed into a plugin folder.

x86_64 under Rosetta (ORB_CD_ISO, ORB_THIRDPARTY_MODS_DIR, scratch ORB_UI_CONFIG): `cargo test --workspace --locked --no-fail-fast` 1559 passed, 0 failed, 9 ignored (146 test binaries and doc tests), the same counts as native arm64. clippy --workspace --all-targets --locked -D warnings ok; plugin job steps (xtask bundle --release, validate-plugin.sh, test-pkg-scripts.sh) ok; extra: thirdparty test with the songs folder: 395 mods load, 6493 renders equal rbhost's, 0 fail. pluginval_macOS.zip 1.0.4 is universal (x86_64 arm64).
Native: cargo test --workspace 1559 passed, 0 failed, 9 ignored; clippy ok; cargo +nightly fmt --all --check ok; actionlint on both workflows ok.

Image (actions/runner-images macos-15 readme, image 20261215.0925.1): default Xcode 16.4, the same default as the arm64 image; rustup 1.29.1, Python 3.14.7.

Not shown by Rosetta, so unverified until a real run: the build with Xcode 16.4 (this Mac has 26.3); the image's preinstalled tools and environment; disk (measured here: 7.3 GB x86_64 target folder after tests, clippy and the plugin bundle; 1.4 GB for the package build) and RAM; speed and job duration on the Intel VM (the x86_64 package job there took 10 to 12 minutes in recent release runs); a real Intel CPU and its feature detection; audio/MIDI device behavior of that VM in tests; cold rust-cache on the first run.

CI job names that change: `clippy and test (macos-latest)` -> `clippy and test (macos-15-intel)`, `plugin validators (macos-latest)` -> `plugin validators (macos-15-intel)`. No branch rule depends on them (read-only gh: main has no branch protection; the one ruleset has only deletion and non_fast_forward). release.yml job names are unchanged.

Review round 1 (send back, docs only), fixed by the supervisor: AGENTS.md said all release packages are built on native runners; docs/building.md's sentence on what covers arm64 macOS tests reworded.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
All macOS jobs of ci.yml and release.yml run on macos-15-intel; the aarch64-apple-darwin package, DMG and pkg are cross-built there with the unchanged scripts, and bin-*/plugins-* are kept 7 days. docs/building.md has "The macOS runners". Verified under Rosetta with an x86_64 host toolchain: cross-built arm64 artifacts (arch and signatures ok, orb 176 of 176 equal), x86_64 and arm64 workspace tests 1559 passed, 0 failed, clippy, fmt, actionlint, plugin validators. Unverified until a push: the real GitHub run (Xcode 16.4, image, disk, duration). CI job names change to (macos-15-intel).
<!-- SECTION:FINAL_SUMMARY:END -->
