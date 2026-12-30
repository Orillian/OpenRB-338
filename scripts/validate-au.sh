#!/usr/bin/env bash
# Runs Apple's auval on the five Audio Units of `cargo xtask au --release` (task-366;
# docs/plugin.md section 15, docs/building.md "The plugin"). auval finds an AU only through the
# system's registry, so the component is installed into ~/Library/Audio/Plug-Ins/Components
# first (replacing a copy of the same name there) and the registrar is restarted to rescan.
# A failure of any of the five exits 1.
#
#   scripts/validate-au.sh [BUNDLE_DIR]      default: target/bundled
#
# macOS only. The codes are src/au.rs's AU_PLUGINS and AU_MANUFACTURER.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
bundles=${1:-$root/target/bundled}
component=$bundles/OpenRB-338.component
[ "$(uname -s)" = Darwin ] || { echo "auval: macOS only" >&2; exit 1; }
[ -e "$component" ] || { echo "no $component (cargo xtask au --release)" >&2; exit 1; }

dest=$HOME/Library/Audio/Plug-Ins/Components
mkdir -p "$dest"
rm -rf "$dest/OpenRB-338.component"
ditto "$component" "$dest/OpenRB-338.component"
# the registrar caches the components it has seen; restarting it makes it rescan
killall -9 AudioComponentRegistrar 2>/dev/null || true
# wait until the registry lists the instrument
for _ in $(seq 1 30); do
    auval -s aumu 2>/dev/null | grep -q 'Rb38 OpRb' && break
    sleep 1
done

status=0
for code in "aumu Rb38" "aufx RPcf" "aufx RDst" "aufx RDly" "aufx RCmp"; do
    # shellcheck disable=SC2086
    echo "=== auval -v $code OpRb"
    # shellcheck disable=SC2086
    if auval -strict -v $code OpRb; then :; else status=1; echo "auval FAILED: $code OpRb" >&2; fi
done
[ $status -eq 0 ] && echo "auval: all five passed" || echo "auval: FAILED" >&2
exit $status
