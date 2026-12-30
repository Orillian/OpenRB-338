#!/usr/bin/env bash
# Builds dist/<target>/OpenRB-338-Plugins-<YYYY.MMDD.HHMM>-<target>.pkg for one macOS target
# (task-238): the installer of the VST3 plugin and the Audio Units (task-366), a release asset
# of its own next to the .dmg (the user's decision, 2026-11-17).
#
#   scripts/package-pkg.sh aarch64-apple-darwin|x86_64-apple-darwin
#
# Takes the bundles scripts/build.sh made in dist/<target>/plugins/ (signed ad hoc by the
# bundler, checked here): release.yml runs this after scripts/package.sh, in its macos job.
# It builds nothing else. Environment as scripts/package-dmg.sh.
# The pkg is written as partial-<name> and renamed at the end, so a failed run leaves no file
# under the pkg's name. Pkgs of other versions in the folder are kept.
#
# Why a pkg and not a link in the .dmg: macOS does not create /Library/Audio/Plug-Ins/VST3, so a
# link to it is broken on a fresh Mac and a drop onto a link does not work. A pkg creates its
# install path.
# Two component packages (the VST3, the Audio Units), joined by productbuild. The component plist
# is an empty array: pkgbuild then records no bundle in the package, so the Installer does not look for "the same bundle"
# elsewhere by identifier (and it would also find a copy in a project folder) and just writes the
# files at the fixed install path. The preinstall script (scripts/pkg/preinstall) removes the old
# bundle first, so an upgrade leaves no stale file inside it, and removes the OpenRB-338.clap of
# the earlier releases (CLAP was dropped, task-278) and forgets that release's CLAP receipt.
# The Audio Units' package has a preinstall of its own (scripts/pkg/preinstall-au) that removes
# the old OpenRB-338.component only.
# The welcome page of the Installer (productbuild --resources) says how to open the unsigned
# package and how to remove the plugin, as nothing else is next to the file.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
dist=${DIST:-$root/dist}
target=${1:?usage: scripts/package-pkg.sh aarch64-apple-darwin|x86_64-apple-darwin}
case $target in
    aarch64-apple-darwin) arch=arm64 hostarch=arm64 ;;
    x86_64-apple-darwin) arch=x86_64 hostarch=x86_64,arm64 ;;
    *) echo "not a macOS target: $target" >&2; exit 1 ;;
esac
export SOURCE_DATE_EPOCH=${SOURCE_DATE_EPOCH:-$(date +%s)}
version=$("$root/scripts/version.sh")
out=$dist/$target
pkg=$out/OpenRB-338-Plugins-$version-$target.pkg
partial=$out/partial-OpenRB-338-Plugins-$version-$target.pkg
# a pkg of this version from an earlier run must not survive a failed one
rm -f "$pkg" "$partial"

pkgwork=$out/pkgwork
rm -rf "$pkgwork"
mkdir -p "$pkgwork/pkgs" "$pkgwork/resources"
p=OpenRB-338.vst3
au=OpenRB-338.component
for b in "$p" "$au"; do
    [ -e "$out/plugins/$b" ] || { echo "missing $out/plugins/$b" >&2; exit 1; }
    codesign --verify --strict --deep "$out/plugins/$b"
done
for bin in "$p/Contents/MacOS/OpenRB-338" "$au/Contents/MacOS/OpenRB-338" \
    "$au/Contents/PlugIns/OpenRB-338.clap/Contents/MacOS/OpenRB-338"; do
    lipo -archs "$out/plugins/$bin" | grep -qx "$arch" \
        || { echo "$bin is not $arch only" >&2; exit 1; }
done
mkdir -p "$pkgwork/root" "$pkgwork/scripts" "$pkgwork/root-au" "$pkgwork/scripts-au"
cp -R "$out/plugins/$p" "$pkgwork/root/$p"
cp -R "$out/plugins/$au" "$pkgwork/root-au/$au"
# no extended attributes (a quarantine flag, com.apple.provenance) in the payload: pkgbuild
# would store each as a ._ file
xattr -cr "$pkgwork/root/$p" "$pkgwork/root-au/$au"
codesign --verify --strict "$pkgwork/root/$p"
codesign --verify --strict --deep "$pkgwork/root-au/$au"
# the preinstall script (scripts/pkg/preinstall, tested by scripts/test-pkg-scripts.sh): removes
# the old VST3 bundle and the OpenRB-338.clap of the earlier releases (only that bundle)
cp "$root/scripts/pkg/preinstall" "$pkgwork/scripts/preinstall"
chmod 755 "$pkgwork/scripts/preinstall"
cp "$root/scripts/pkg/preinstall-au" "$pkgwork/scripts-au/preinstall"
chmod 755 "$pkgwork/scripts-au/preinstall"
cat > "$pkgwork/component.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<array/>
</plist>
EOF
pkgbuild --quiet --root "$pkgwork/root" \
    --component-plist "$pkgwork/component.plist" \
    --install-location "/Library/Audio/Plug-Ins/VST3" \
    --scripts "$pkgwork/scripts" \
    --identifier "net.emphased.openrb338.plugin.vst3" --version "$version" \
    --ownership recommended "$pkgwork/pkgs/vst3.pkg"
pkgbuild --quiet --root "$pkgwork/root-au" \
    --component-plist "$pkgwork/component.plist" \
    --install-location "/Library/Audio/Plug-Ins/Components" \
    --scripts "$pkgwork/scripts-au" \
    --identifier "net.emphased.openrb338.plugin.au" --version "$version" \
    --ownership recommended "$pkgwork/pkgs/au.pkg"

cat > "$pkgwork/resources/welcome.txt" <<EOF
OpenRB-338 plugins $version

The plugins of OpenRB-338, an engine that reimplements Propellerhead ReBirth RB-338 2.01: the
instrument and the four effects (PCF, Distortion, Delay, Compressor), as VST 3 and as Audio
Units (Logic Pro, GarageBand).

This installs, for all users (it asks for an admin password once):
  OpenRB-338.vst3 into /Library/Audio/Plug-Ins/VST3
  OpenRB-338.component into /Library/Audio/Plug-Ins/Components
The folders are created if they do not exist. Installing again replaces the old bundles. Rescan
plugins in your host afterwards (Logic Pro and GarageBand check new Audio Units when they
start).

This installer is not signed or notarized, so macOS blocks it the first time you open it:
  - macOS 15 (Sequoia) and newer: open it once (it is refused), then System Settings >
    Privacy & Security, scroll to Security, click "Open Anyway" and confirm.
  - macOS 14 and older: right-click the installer, choose Open, then Open.
The plugins are signed ad hoc only. They are not quarantined, so they need no xattr command
(checked on macOS 15). If a host still refuses one: sudo xattr -dr com.apple.quarantine on the
bundle.

To remove the plugins, delete /Library/Audio/Plug-Ins/VST3/OpenRB-338.vst3 and
/Library/Audio/Plug-Ins/Components/OpenRB-338.component (a pkg has no uninstaller).
EOF

cat > "$pkgwork/distribution.xml" <<EOF
<?xml version="1.0" encoding="utf-8"?>
<installer-gui-script minSpecVersion="2">
    <title>OpenRB-338 Plugins</title>
    <welcome file="welcome.txt" mime-type="text/plain"/>
    <options customize="never" require-scripts="false" hostArchitectures="$hostarch"/>
    <domains enable_anywhere="false" enable_currentUserHome="false" enable_localSystem="true"/>
    <choices-outline>
        <line choice="vst3"/>
        <line choice="au"/>
    </choices-outline>
    <choice id="vst3" title="VST3 plugin" start_selected="true" start_enabled="true" start_visible="true" description="OpenRB-338.vst3, installed in /Library/Audio/Plug-Ins/VST3 for all users.">
        <pkg-ref id="net.emphased.openrb338.plugin.vst3"/>
    </choice>
    <choice id="au" title="Audio Units" start_selected="true" start_enabled="true" start_visible="true" description="OpenRB-338.component, installed in /Library/Audio/Plug-Ins/Components for all users.">
        <pkg-ref id="net.emphased.openrb338.plugin.au"/>
    </choice>
    <pkg-ref id="net.emphased.openrb338.plugin.vst3" version="$version" onConclusion="none">vst3.pkg</pkg-ref>
    <pkg-ref id="net.emphased.openrb338.plugin.au" version="$version" onConclusion="none">au.pkg</pkg-ref>
</installer-gui-script>
EOF
productbuild --quiet --distribution "$pkgwork/distribution.xml" \
    --resources "$pkgwork/resources" --package-path "$pkgwork/pkgs" "$partial"
rm -rf "$pkgwork"
mv "$partial" "$pkg"
ls -l "$pkg"
