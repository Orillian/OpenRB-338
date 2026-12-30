---
id: TASK-366
title: >-
  Plugin: Audio Unit (AUv2) builds of the instrument and the effects via
  clap-wrapper
status: Done
assignee:
  - '@agent-complex'
created_date: '2026-12-03T09:37:00Z'
updated_date: '2026-12-30T12:57:00Z'
labels:
  - player
  - ui
  - docs
dependencies:
  - TASK-371
references:
  - crates/orb-plugin/src/lib.rs
  - docs/plugin.md
  - docs/building.md
priority: low
type: feature
ordinal: 333700
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: the user (2026-12-03) wants OpenRB-338 as Audio Units (AUv2) for Logic and GarageBand, the instrument and the four effect plugins (task-351), from the existing plugin code. Not scheduled: the user asked to file this without putting it in a milestone.

Approach (the cheapest, from the 2026-12-03 discussion):
- Build a CLAP of the plugins with stock nice-plug, as a build step only. CLAP stays unshipped (dropped by task-278).
- Wrap that CLAP into AUv2 with clap-wrapper (github.com/free-audio/clap-wrapper, MIT, CMake).
- No nice-plug fork: stock nice-plug's CLAP export reports continuous FloatParams as 0..1 (stepped as 0..steps), like VST3. That's fine for AU, because no AU has been released and hosts show the plugin's value text. The forked range of task-275/276 is not needed (the user, 2026-12-03).
- Alternative only if this route is blocked: the VST3 SDK's AU wrapper.

Scope:
- The instrument as a music device (aumu), with its aux output buses as AU output buses (Logic's Multi-Output).
- OpenRB-338 PCF, Distortion, Delay and Compressor as effects (aufx), stereo in and out.
- Fixed four-letter type, subtype and manufacturer codes per plugin. After the first AU release they follow the plugin-state rule (released AU states and parameter ids must keep loading).
- Build and packaging: xtask, scripts/package.sh, the macOS installer, and docs/building.md and docs/plugin.md. Find out whether one .component bundle with five components or five bundles is simpler.
- Checks:
  - Apple's auval passes for all five, locally and in CI on macOS;
  - the user's check in Logic (and GarageBand): the instrument plays with host sync, multi-out works, the effects process, the editors open and resize, state saves and loads;
  - record how Logic displays the parameter values (our text or 0..1).

Start as a spike: the instrument plus the PCF effect first (both AU kinds, host sync), then the rest.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 OpenRB-338 and the four effect plugins build as AUv2 from the same code (a CLAP build wrapped by clap-wrapper, stock nice-plug), with fixed AU codes recorded in docs/plugin.md
- [x] #2 The instrument's aux outputs appear as AU output buses usable as Logic's Multi-Output
- [x] #3 Packaging installs the AUs on macOS; docs/building.md and docs/plugin.md describe them
- [x] #4 cargo test --workspace, clippy and nightly fmt pass
- [x] #5 auval passes for all five locally (the first CI run: the follow-up task)
- [x] #6 The user checks the instrument in Logic: play, four MIDI channels, multi-out, editor, automation (the effects, saving and a bounce: the follow-up task)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Spike: give the instrument and the four effects ClapPlugin impls (the instrument keeps the released CLAP id io.github.pingw33n.openrb-338), and a CLAP entry of our own (src/au.rs, behind a cargo feature `au`, off by default, so the VST3 library is unchanged) that serves nice-plug's plugin factory plus clap-wrapper's clap.plugin-factory-info-as-auv2.draft0 factory with fixed type, subtype and manufacturer codes. nice_export_clap! cannot be used: its no_mangle clap_entry answers only the plugin factory.
2. A CMake project (crates/orb-plugin/au/) that fetches clap-wrapper, the CLAP SDK and Apple's AudioUnitSDK as pinned archives checked by SHA-256 (FetchContent URL + URL_HASH, no CPM) and wraps the staged OpenRB-338.clap (embedded in Contents/PlugIns) into one OpenRB-338.component with five AudioComponents.
3. xtask: `cargo xtask au [--release|--profile P] [--target T] [--no-build]` builds orb-plugin with the au feature, stages the CLAP bundle, runs cmake and ninja, puts OpenRB-338.component into target/bundled/, signed ad hoc.
4. Check the instrument and the PCF: auval -v aumu/aufx, REAPER (AU list, a song with host sync, the multi-outs, the editor and its resize). Then the other three effects.
5. Packaging: scripts/build.sh (macOS: the component into dist/<target>/plugins/), package.sh, package-pkg.sh (a second component package and choice for /Library/Audio/Plug-Ins/Components; preinstall removes the old component), the READMEs; CI: a macOS job that builds the AU and runs auval on all five (scripts/validate-au.sh).
6. Unit tests (the codes table, the factory's answers, the CLAP descriptors), docs/plugin.md (a new section: the AU build, the codes, how the host displays parameter values) and docs/building.md.
7. A Decide: task for one bundle vs five (implemented: one bundle). Workspace tests, clippy, fmt, the REAPER VST3 test; one commit.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Branch: worktree-agent-af6c232dbc7f36e01 (based on next, f47943d).

Spike (2026-12-04), instrument and PCF first, then all five:
- Route: stock nice-plug 0.4.2 (no fork). Its nice_export_clap! cannot be used: its no_mangle clap_entry answers only the plugin factory, and clap-wrapper's build helper (src/detail/auv2/build-helper/build-helper.cpp, buildUnitsFromClap) needs the factory clap.plugin-factory-info-as-auv2.draft0 for per-plugin type/subtype in a multi-plugin CLAP; without it the subtype is 4 chars of std::hash(clap id) (not fixed across toolchains) and the type comes from features[0]. So crates/orb-plugin/src/au.rs has its own entry: nice-plug's public PluginDescriptor and Wrapper (what the macro uses) plus the AUv2 info factory. Exported only with the cargo feature `au` (off by default): the VST3 library has no clap_entry (tests/exports.rs the_vst3_library_has_no_clap_entry).
- clap-wrapper fetch: CMake FetchContent of pinned release archives with URL_HASH SHA256 (clap-wrapper v0.18.0 = c3a2531a5e66572b4246fc64271e2103d0de37bb, sha256 24bae598...; CLAP SDK 1.2.10, 58fdb977...; AudioUnitSDK-1.1.0, 32ab1f61...; the SDK versions clap-wrapper 0.18.0 itself pins in cmake/base_sdks.cmake). Chosen over vendoring: three repos (clap-wrapper alone carries fmt, VST3/AAX/standalone code) would add a large third-party tree for a macOS-only build step; a hash-checked archive is as reproducible (the build fails on any change) and needs no CPM (CLAP_WRAPPER_DOWNLOAD_DEPENDENCIES OFF, SDK roots given).
- One bundle with five AudioComponents (clap-wrapper's multi-plugin mode, one embedded CLAP at Contents/PlugIns/OpenRB-338.clap, entry points wrapAsAUV2_inst0..4Factory). Simpler than five: one CLAP build, one CMake target, one install path, the same shape as the VST3 bundle with five classes. Filed as a Decide task with this recommendation.
- Codes: manufacturer OpRb ("OpenRB-338"); aumu Rb38 (instrument), aufx RPcf, RDst, RDly, RCmp. CLAP ids: the instrument keeps the released CLAP id io.github.pingw33n.openrb-338 (task-278's removed code, commit 44a54f5); effects io.github.pingw33n.openrb-338.{pcf,distortion,delay,compressor}. AU version = YYYY.M.D of the build date (clap-wrapper encodes major<<16|minor<<8|bugfix; the package version YYYY.MMDD.HHMM would overflow the 8-bit fields and not grow monotonically).
- auval -strict -v on all five (macOS 15.6 here, auval 1.10.0): AU VALIDATION SUCCEEDED for all five. Warnings only: the effects lack Tail Time and Bypass Effect (recommended properties), and "AU implements MusicDeviceMIDIEvent but is of type 'aufx'" (clap-wrapper's base class gives every AU a MIDI entry). The instrument: 27 stereo output buses named Mix, 303-1, 303-2, 808, 909, 808 BD ... 909 RC; latency property passes; one Cocoa view.
- Parameter display: the AU parameters carry the CLAP ranges of stock nice-plug: a continuous FloatParam is 0..1, a stepped one 0..steps, a bool a Boolean; all have "Values Have Strings", so hosts show the plugin's text. auval prints min/default/max through that text (Shuffle "Minimum = 0, Default = 64, Maximum = 127"; Compressor Insert, Indexed, "Off .. Channel 4"). REAPER 7.86 (TrackFX_GetParam/GetFormattedParamValue): continuous 0..1 shown with our text ('64', '100'), stepped ones in their step range (Pattern 0..31 'A1', PCF Wave 0..54 '24', Delay Steps 0..31 '3'), booleans 0..1 with REAPER's own 'on'/'off' (the VST3 shows our 'On'). The AU parameter order is the CLAP param ids' sorted order (clap-wrapper's default; stock nice-plug has no clap.plugin-auv2-param-ordering), not the VST3 list's order. Logic's/GarageBand's display is the user's check.
- REAPER check (REAPER 7.86 arm64, scratch reaper.ini, AU from ~/Library/Audio/Plug-Ins/Components): AUi "OpenRB-338 (OpenRB-338)" and AU "OpenRB-338 PCF/Distortion/Delay/Compressor (OpenRB-338)" are listed and insert; the instrument has 0 in / 54 out pins. Render comparison: AU twins of tests/reaper/outputs_routed.vst3.RPP (host-synced song, the four device outputs routed to stem tracks) made by replacing the VST3 block with an AU block that carries the same nice-plug state in the AU ClassInfo plist "data" and the same pin map; rendered with -renderproject and compared sample by sample with the VST3 render. Master, 303-1, 303-2, 808: identical. 909 stem: differs only in 30996 samples whose VST3 value is 0.0 and the AU value below 5.5e-17 (7770 of them denormal): the VST3 path runs with flush-to-zero and the AU path without (the 909 bus decays into denormals); nothing above 1e-16 differs. With the effects on the stems (PCF on 303-1, Distortion on 303-2, Delay on 808, Compressor on 909, defaults; VST3 effects vs AU effects): 303-1, 303-2, 808, Master identical, 909 the same sub-1e-16 difference.
- Failed first: a REAPER bounce had a silent gap of 2816 frames at frame 129472 and the song shifted after it, in 1 of 4 renders. Cause: nice-plug 0.4.2's CLAP wrapper calls host request_restart when the latency changes (0 to 64 after the first activation, Task::LatencyChanged, wrapper.rs:439) and when the process mode changes (offline render, wrapper.rs:3383); clap-wrapper's AU performs the restart on its next idle tick (wrapasauv2.cpp onIdle, _requestRestart) while rendering: silent renders while deactivated, and the new activation rebuilds the engine from the state. Fix in src/au.rs: the plugins get a copy of the host's clap_host whose request_restart does nothing (the latency is fixed per rate and read live through the latency extension, GetLatency wrapasauv2.cpp:1012; the process mode is unused). After it: 5 of 5 renders of each project identical (Master), the plugin log shows no extra activation.
- Editor in REAPER: TrackFX_Show opens the instrument's and the PCF's editors (TrackFX_GetOpen true; the size log ORB_PLUGIN_SIZE_LOG shows set_parent and set_size 656x532 for the instrument, 480x387 for the PCF). Screenshots could not be taken (screen recording is not permitted for the agent's processes), and the resize by the grip needs a mouse: left to the user's GarageBand check.
- State: the renders above load the state through the AU ClassInfo (clap-wrapper's WRAPPER dictionary, kAUPresetDataKey "data" = nice-plug's CLAP state: u64 length + the same JSON as the VST3 state); the probe's saved chunk holds the same JSON.
Commands: scratch scripts bin/au_rpp.py (VST3 RPP -> AU twin), bin/render_cmp.sh CASE [--fx], bin/au_repeat.sh DIR N, reaper/probe.lua (lists the AUs, params, chunks).

Build, packaging and checks (2026-12-04):
- Failed hypothesis, found on the second build: a second `cargo xtask au` made a component that auval and the registry did not see (auval: "Cannot get Component's Name strings"). Its Info.plist was CMake's default bundle plist without AudioComponents: clap-wrapper copies its generated auv2_Info.plist in a PRE_BUILD step, a second configure wrote CMake's plist, and a build that relinked nothing did not copy clap-wrapper's back. xtask now puts build/openrb338_auv2-build-helper-output/auv2_Info.plist into the component after the build (and fails if it has no AudioComponents). Checked: a fresh build (target/au removed) and a repeated build both register and pass auval.
- Final checks on the branch's build: scripts/validate-au.sh: AU VALIDATION SUCCEEDED for all five (auval -strict -v); REAPER AU twin of outputs_routed with the four effects, 2 more renders: Mix, 303-1, 303-2, 808 identical to the VST3, the 909 stem only the sub-1e-16 flush-to-zero difference.
- Packaging: scripts/build.sh runs `cargo xtask au --profile dist --locked --target T` for the macOS targets after the VST3 bundle and copies OpenRB-338.component to dist/<target>/plugins/; package.sh puts it into the macOS archives (README: the Components folder, xattr line); package-pkg.sh adds a component package net.emphased.openrb338.plugin.au (install location /Library/Audio/Plug-Ins/Components, preinstall scripts/pkg/preinstall-au removes only the old OpenRB-338.component) and a choice "Audio Units"; release.yml makes the embedded CLAP library executable after the artifact download. Dry run of package-pkg.sh on the built bundles: pkgutil --expand shows au.pkg (relocatable false, install-location /Library/Audio/Plug-Ins/Components, Scripts/preinstall) and vst3.pkg, the Distribution with both choices. scripts/test-pkg-scripts.sh passes (now also preinstall-au).
- CI: ci.yml job `au` (macos-latest): cargo xtask au --release --locked, scripts/validate-au.sh. Linux and Windows jobs unchanged (the feature is off by default; the AU build is macOS only).
- Tests: cargo test --workspace 1384 passed, 0 failed, 8 ignored; cargo test -p orb-plugin --test reaper with ORB_REAPER (REAPER 7.86, the VST3 projects): 7 passed; cargo clippy --all-targets -D warnings clean, also with --features orb-plugin/au for orb-plugin and xtask; cargo +nightly fmt --all --check clean.
- Installed for the user's check: ~/Library/Audio/Plug-Ins/Components/OpenRB-338.component (the branch's build, by scripts/validate-au.sh; the registrar restarted; auval -a lists aumu Rb38 OpRb and aufx RPcf/RDst/RDly/RCmp OpRb). Nothing touched in ~/Library/Audio/Plug-Ins/VST3.
- GarageBand (the supervisor's message of 2026-12-04: the user checks in GarageBand, not Logic): GarageBand reads the same AU registry that auval -a lists; whether its own scan accepts the five was not checked (no UI access for the agent). GarageBand has no multi-output instruments: the Multi-Output check of criterion 3 is Logic-only.
Follow-ups filed: task-371 (Decide: one .component with five components, implemented, or five bundles; task-366 depends on it), task-372 (the plugin's output depends on the host's flush-to-zero mode).

The user's check (criterion 5): GarageBand instead of Logic (the supervisor, 2026-12-04: GarageBand is installed on this Mac, Logic is not). GarageBand has no multi-output instruments, so criterion 3's Multi-Output check is Logic-only and stays open with criterion 5. Steps:
1. The component is installed for the user at ~/Library/Audio/Plug-Ins/Components/OpenRB-338.component (the branch's build; scripts/validate-au.sh put it there and restarted AudioComponentRegistrar). auval -a lists the five; GarageBand reads the same registry.
2. Start GarageBand. Settings > Audio/MIDI: "Enable Audio Units" must be on. GarageBand validates new AUs at its start; a failure shows a dialog.
3. New empty project, Software Instrument track. Open the Smart Controls (B), Plug-ins, the Instrument slot: Audio Units > OpenRB-338 > OpenRB-338. The editor opens: check it draws, drag its resize grip (it should resize the window), File > Open a song.
4. Press Play: the song follows GarageBand's transport and tempo (start from bar 1 and from another bar; change the tempo). Play notes from a MIDI region or the keyboard to select patterns (docs/plugin.md section 8).
5. Effects: on an audio track (or the instrument track), an Audio FX slot: Audio Units > OpenRB-338 > OpenRB-338 PCF, Distortion, Delay, Compressor. Each processes; the Delay outputs only its echoes (a send effect, section 14.1), so as an insert it replaces the dry signal. Check whether the Delay's echoes continue after the region ends (the AU has no Tail Time).
6. State: change controls and the pattern, save the project, close, reopen: the song, patterns and settings are back; the editor size too.
7. Parameter display: Track > Show Automation (A), pick an OpenRB-338 parameter: note whether GarageBand shows the plugin's text (64, A1, On) or 0..1 values.
8. Share > Export Song to Disk: the bounce has no gap or jump (the restart fix, docs/plugin.md 15.1).
9. Multi-Output (Logic only, not possible in GarageBand): in Logic, the instrument as "OpenRB-338 (Multi-Output)" with aux channels for 303-1 ... 909 RC.

2026-12-04: shelved by the user (Logic needs the latest macOS; GarageBand cannot drive the four channels from separate clips). The work is on the local branch `au`, one commit db215ce on next 7551968: cargo xtask au, clap-wrapper v0.18.0, one .component with five AUs (aumu Rb38, aufx RPcf/RDst/RDly/RCmp, manufacturer OpRb), auval -strict passing, REAPER renders equal to the VST3. That commit also files task-371 (Decide: one .component or five) and task-372 (REAPER flush-to-zero difference on the 909 stem). Open when resumed: review, the user's check in Logic (Multi-timbral, Multi-Output) or GarageBand, task-371.

2026-12-30: rebased onto main 7d5da43 for the user's test (db215ce before). Conflicts: release.yml (main's one-job macOS build kept; it packages in place, so the chmod of the embedded CLAP is not needed) and this file. The CI job au moved to macos-15-intel (task-391).

2026-12-30: the user checked the AU in Logic Pro (macOS 27.3): the instrument loads, four tracks on MIDI channels 1-4 play the four devices at once, Multi-Output aux strips work (task-393 changed what the outputs carry), automation records and shows the plugin's values (0-127, On/Off, A1..). GarageBand, a bounce and each effect plugin were not reported on separately.

2026-12-30, review round 1 (send back): criteria 2 and 5 were ticked beyond the evidence, so they now say what was checked and the rest is the follow-up task 'Audio Unit: checks left for the first CI and release run'. The release builds arm64 on an Intel Mac, where clap-wrapper's helper cannot load an arm64 CLAP: cargo xtask au now builds a host CLAP for the helper, the CMake project universal, and thins the component (tried x86_64 on arm64). Stale doc lines fixed. Decision task-371: one bundle.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The instrument and the four effect plugins build as Audio Units (AUv2) on macOS: `cargo xtask au --release` builds orb-plugin with the new feature `au` (a CLAP entry of our own in src/au.rs on stock nice-plug 0.4.2's descriptors and wrappers, plus clap-wrapper's AUv2 info factory with the fixed codes) and wraps it with clap-wrapper v0.18.0 (CMake, pinned archives with SHA-256) into one OpenRB-338.component with five AudioComponents. The VST3 library is unchanged and exports no CLAP entry. Codes (docs/plugin.md section 15): manufacturer OpRb; aumu Rb38 (OpenRB-338), aufx RPcf, RDst, RDly, RCmp.

Branch worktree-agent-af6c232dbc7f36e01, one commit (based on next).

Results: auval -strict -v passes for all five (warnings only: no Tail Time and Bypass Effect on the effects; the aufx MIDI entry of clap-wrapper). REAPER 7.86: the five listed and inserted; AU twins of the outputs_routed REAPER project (host-synced song, four device outputs routed to stems, plus the four effects on the stems) render identical to the VST3 on the Mix and the 303-1, 303-2 and 808 stems; the 909 stem differs only below 5.5e-17 (REAPER's flush-to-zero for VST3 and not for AU; task-372). Editors open (instrument 656x532, PCF 480x387). Found and fixed: nice-plug's CLAP wrapper requests a host restart on the first latency report and on an offline-render switch, and clap-wrapper's AU carried it out mid-bounce (a 2816-frame gap, the song shifted); the plugins now get a host copy whose request_restart does nothing. Also fixed: a repeated CMake build left CMake's default Info.plist in the component; xtask puts clap-wrapper's in place.

Packaging: scripts/build.sh (macOS) adds the component to dist/<target>/plugins/, package.sh to the macOS archives, package-pkg.sh a second component package and choice "Audio Units" (/Library/Audio/Plug-Ins/Components, preinstall-au); ci.yml has a macOS job `au` (build + scripts/validate-au.sh). docs/plugin.md section 15 and docs/building.md "The plugin" describe it.

Tests: cargo test --workspace 1384 passed, 0 failed (8 ignored); REAPER VST3 test 7 passed; clippy (also with the au feature) and nightly fmt clean; scripts/test-pkg-scripts.sh; package-pkg.sh dry run.

Open: criterion 5, the user's check in GarageBand (steps in the notes; Multi-Output is Logic-only). Decisions filed: task-371 (one bundle, implemented, or five). Follow-up: task-372. The CI job `au` first runs after the push: the supervisor watches it.
<!-- SECTION:FINAL_SUMMARY:END -->
