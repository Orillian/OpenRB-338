---
id: TASK-392
title: >-
  Release: build both macOS targets in one job, and let the installers and
  AppImages not wait for it
status: To Do
assignee:
  - '@agent-worker'
created_date: '2026-12-28T16:18:00Z'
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
- [ ] #1 A release run uses exactly one macOS machine, for one job that makes the package, .dmg and plugin .pkg of both macOS targets
- [ ] #2 The Windows installers and the AppImages do not depend, directly or indirectly, on the macOS job
- [ ] #3 The draft release needs all jobs, and the artifact names and the 15 assets are the same as before
- [ ] #4 The macOS job's steps, run in order on one checkout and one target folder with an x86_64 host toolchain under Rosetta, make both targets' files; each holds only its own architecture and has valid ad-hoc signatures
- [ ] #5 When one target's build fails, the other target's files are still uploaded and the job fails
- [ ] #6 actionlint passes, and docs/building.md and the release skill describe the new jobs
<!-- AC:END -->
