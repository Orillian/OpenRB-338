---
id: TASK-392
title: >-
  Release: build both macOS targets in one job, and let the installers and
  AppImages not wait for it
status: Done
assignee:
  - '@agent-worker'
created_date: '2026-12-28T16:18:00Z'
updated_date: '2026-12-28T17:22:00Z'
labels:
  - tools
dependencies:
  - TASK-391
references:
  - .github/workflows/release.yml
  - scripts/package.sh
  - scripts/package-dmg.sh
  - scripts/package-pkg.sh
  - scripts/release-assets.sh
  - docs/building.md
  - .claude/skills/release/SKILL.md
priority: high
type: enhancement
ordinal: 352800
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: GitHub is short of hosted Macs. task-391 moved the release's macOS jobs from arm64 to macos-15-intel, but on 2026-12-28 the Intel machines were short too: in release run 52328465576 `package (aarch64-apple-darwin)` was cancelled after 15 minutes with zero steps ("The job was not acquired by Runner of type hosted even after multiple attempts"), and Intel jobs that did start had waited 5 to 10 minutes. A release needs four Mac jobs (two `package`, two `dmg`), and one missing machine skips every DMG, Windows installer and AppImage, because those jobs need the whole `package` matrix. The user approved both changes below on 2026-12-28.

What:
1. release.yml: one job `macos` on macos-15-intel replaces the two macOS entries of `package` and the whole `dmg` job. It builds both targets with scripts/package.sh, then each target's .dmg (scripts/package-dmg.sh) and plugin .pkg, and uploads the same artifact names as now for what users and the draft release get: package-<target>, dmg-<target>, pkg-<target>. bin-* and plugins-* of the macOS targets are no longer needed between jobs: drop them unless something else downloads them. A target's finished packages are uploaded even when the other target fails, and the job still fails then.
2. `installer` and `appimage` need only `prepare` and the Linux and Windows `package` jobs, so they run when no Mac is free. If a simple split also makes the installers independent of the Linux packages and the AppImages of the Windows ones, do it; do not duplicate steps for it.
3. The draft release (`release` job) still needs every job and keeps its asset check (scripts/release-assets.sh, 15 assets): no draft without the Mac files.
4. "Re-run failed jobs" days later must work: only `macos` runs again, then `release`, from artifacts that are still kept.
5. The cache (Swatinem/rust-cache) holds both targets under one key; check the size against GitHub's 10 GB repository limit, and the free disk of the image (about 14 GB is documented as guaranteed; the x86_64 target folder of tests, clippy and bundle was 7.3 GB in task-391). Set a job timeout that is generous but not the default 6 hours.
6. docs/building.md (the release.yml section and "The macOS runners"), the comments of release.yml, AGENTS.md if its line changes, and .claude/skills/release/SKILL.md where it names jobs or a macOS shortage.

ci.yml is out of scope. No push or GitHub run from the agent; the supervisor does that with the user's word.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A release run uses exactly one macOS machine, for one job that makes the package, .dmg and plugin .pkg of both macOS targets
- [x] #2 The Windows installers and the AppImages do not depend, directly or indirectly, on the macOS job
- [x] #3 The draft release needs all jobs, and the artifact names and the 15 assets are the same as before
- [x] #4 The macOS job's steps, run in order on one checkout and one target folder with an x86_64 host toolchain under Rosetta, make both targets' files; each holds only its own architecture and has valid ad-hoc signatures
- [x] #5 When one target's build fails, the other target's files are still uploaded and the job fails
- [x] #6 actionlint passes, and docs/building.md and the release skill describe the new jobs
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. release.yml: job macos (x86 then arm64 in one shell loop: package.sh, package-dmg.sh, package-pkg.sh), six uploads that run after a failed build, overwrite for re-runs; drop dmg and the macOS package entries; release needs macos. installer/appimage keep needs package (splitting it would duplicate steps). 2. Scratch x86_64 toolchain under Rosetta: run the job's run steps extracted from the workflow file on one checkout/target folder; lipo, codesign, sizes, times; break one target on purpose. 3. docs/building.md, release skill, AGENTS.md. 4. actionlint, shellcheck, fmt.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Branch: worktree-agent-a35e04958ca4e3277 (base d533e3f).

Method (Apple Silicon Mac, Rosetta): scratch x86_64 toolchain 1.99.1 (rustup-init from static.rust-lang.org/rustup/dist/x86_64-apple-darwin, SHA-256 f97e49b1...0d40 equal to the published one), `uname -m` x86_64, rustc host x86_64-apple-darwin. A fresh clone of the branch as the one checkout, its own target/. A small Ruby runner read the macos job from .github/workflows/release.yml and ran its `run` steps with `bash --noprofile --norc -eo pipefail`; it applied the steps' `if` and emulated upload-artifact by globbing the path. checkout and rust-cache were not run. SOURCE_DATE_EPOCH from scripts/release-env.sh. Scripts and logs: scratchpad/t392 (run-job.rb, run.sh, full.log, fail-*.log, verify.sh).

Full run: JOB ok, 1032 s for the build step (dist build x86_64 7m53s, aarch64 7m07s, ui-art 33 s, the rest packaging); six uploads.
target/ after both: 2.5 GB (x86_64-apple-darwin 1.1 GB, aarch64-apple-darwin 1.1 GB, host release 220 MB, dist 140 MB); dist/ 204 MB; cargo home 289 MB; against about 14 GB of free disk on the image. zstd of target/ plus registry and git: about 0.96 GB before rust-cache removes the workspace's own artifacts. `gh api .../actions/caches`: 8.99 GB of 10 GB in use now; the four macOS release entries are 437, 436, 135 and 135 MB (1.14 GB), which the one `macos` entry replaces as they age out.
Time on GitHub (estimate, not measured): the x86_64 package job took 10 to 12 minutes on the Intel VM in recent runs, so two targets are about 25 minutes; timeout-minutes is 90.

Signatures (verify.sh, on the uploaded tar.gz, the app copied from the mounted DMG and the expanded pkg): 8 Mach-O files per target, x86_64 ones x86_64 only, aarch64 ones arm64 only. aarch64: all pass codesign --verify --strict, adhoc. x86_64: the app's and the vst3 files pass, adhoc; the three loose binaries of the x86_64 tar.gz (orb, orb-play, OpenRB-338) are NOT signed (Apple's linker signs arm64 only). This is unchanged: the published v2026.1204.1105 x86_64 tar.gz has the same three unsigned ("code object is not signed at all"), Intel Macs do not require a signature, and signing them would change the release's content, so it was not done. App and both vst3 bundles of each target pass codesign --verify --deep --strict.
release-assets.sh on the six real macOS files and eight empty stand-ins of the Linux and Windows names: "wrote SHA256SUMS.txt: 14 files" (15 assets with it).

Failure runs (same checkout and target; a `compile_error!` for one arch appended to crates/orb-cli/src/main.rs, not committed):
- x86_64 broken (the first target): the loop went on, aarch64's three files were uploaded; the build step, the three x86_64 upload steps (no files) and the job FAILED.
- aarch64 broken: x86_64's three files uploaded; the build step, the three aarch64 upload steps and the job FAILED.
By GitHub's documented `if:` semantics (not shown locally): the uploads have `!cancelled()`, so they run after the failed build step; if checkout or the cache step fails, the build step is skipped by the implicit success() and `steps.build.outcome == 'skipped'` skips the uploads; `release` needs `macos` with no status function, so it is skipped; a cancelled or timed-out job uploads nothing.

Job graph: macos needs prepare; installer and appimage need prepare and package (Linux and Windows only); release needs prepare, macos, package, installer, appimage. Not split further: making installers independent of the Linux packages (and AppImages of the Windows ones) needs two package jobs with duplicated steps.
upload-artifact at the pinned SHA: `overwrite` deletes only after files were found, so a failed re-run does not delete the first attempt's artifact.

AGENTS.md's Packages line is still true and was not changed. cargo test was not run: no Rust code or script a test reads changed (the two scripts have comment changes only; version.rs only mentions release.yml in a comment).

Only a real GitHub run can show: that the job gets a Mac; the build with Xcode 16.4 and the image's tools; duration, RAM and disk there; rust-cache with both targets (size after its cleanup, restore); the artifact upload and `overwrite` on "Re-run failed jobs"; the `if:` behavior after a real failure; the draft release end to end.

Review round 1 (send back, two fixes; the third point, AGENTS.md "native runners", was rejected by the supervisor: the line already names the arm64 macOS exception).

1. Half-made packages. package.sh (.tar.gz and .zip), package-dmg.sh and package-pkg.sh now write partial-<name> in the same folder (no upload glob matches it; the .dmg name ends in .dmg, or hdiutil appends it) and `mv` it to the final name as the last step. None of them had a check of the finished file, so none was added. Each removes, at its start, the finals and partials of its own kind for the target, of any version: this also removes older builds of that kind in a local dist/<target>/. A partial stays after a failure until the next run.
Proof (scratchpad/t392/writers.sh, x86_64 host under Rosetta): a PATH shim made gzip, zip (Windows target, stand-in binaries), hdiutil and productbuild fail after writing a cut-short file, with a stale final of an earlier "version" in place. Old scripts (d533e3f): the cut file AND the stale one were left under names the upload globs match, in all four cases. New: only partial-<name>, the globs match nothing, the stale final is gone.
Normal runs, old and new scripts on the same bin/plugins and SOURCE_DATE_EPOCH (both macOS targets and the Windows zip): the same 7 file names; extracted contents equal (diff -r --no-dereference) except the pkgs' Bom, whose lsbom listings (paths, modes, owners, sizes, checksums; 17 entries) are equal; tar -tv modes, owners, sizes and names equal.
2. docs/building.md "What the system shows for an unsigned download": the linker signs arm64 only; the x86_64 .tar.gz binaries are unsigned. No signing added.

The job's steps again for both targets on a fresh clone with a new scratch x86_64 toolchain: JOB ok (build step 939 s), six uploads; architectures right, signatures as before (aarch64 no failure; x86_64 only the three loose binaries unsigned); release-assets.sh 14 files. actionlint and shellcheck scripts/*.sh ok. cargo test not run: `git grep -E 'package(-dmg|-pkg)?\.sh' -- crates tools tests xtask` finds nothing, and the only scripts tests read are version.sh and release-assets.sh, unchanged. Scratch toolchain and clone deleted.

Round 1, changed by the supervisor before the re-review: the scripts removed every earlier build of their kind in dist/<target>/ at the start, which would have deleted the user's own older DMGs and pkgs in a local dist folder. They now remove only the file of exactly the version being built (and its partial). Checked with SKIP_BUILD=1 on a copy of an arm64 bin/ and plugins/: with gzip, hdiutil and productbuild each writing a cut-short file and failing, a stale file of the same version is gone and only partial-<name> is left; a normal run makes the three files, and a .dmg, .pkg and .tar.gz of other versions are kept.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
release.yml has one job, macos (macos-15-intel), for the .tar.gz, .dmg and plugin .pkg of both macOS targets; it replaces the two macOS package entries and the dmg job. installer and appimage need only prepare and the Linux and Windows package jobs; release needs all jobs, with the same artifact names and 15 assets. A failed target leaves the other's files uploaded and the job red; package.sh, package-dmg.sh and package-pkg.sh write partial-<name> and rename on success, so no half-made file is uploaded (review round 1; they also remove that kind's earlier files of the target). docs/building.md and the release skill updated. Verified under Rosetta with an x86_64 host: the job's steps make all six files (16 to 17 min, target 2.5 GB), architectures correct, ad-hoc signatures valid on everything signed; the loose binaries of the x86_64 tar.gz are unsigned, as in the published releases. One-target failures and part-way writer failures behaved as required; old and new scripts give the same names and contents. actionlint, shellcheck, fmt ok; no test reads the changed files. Branch worktree-agent-a35e04958ca4e3277, one commit. Unverified until a real GitHub run: runner, Xcode 16.4, duration, cache, re-run with overwrite.
<!-- SECTION:FINAL_SUMMARY:END -->
