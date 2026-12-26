#!/usr/bin/env bash
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
place="$RUNNER_TEMP/fresh"
export FRESH_OUT="$place/out" FRESH_GIVE="$place/give"
mkdir -p "$FRESH_OUT" "$FRESH_GIVE"
sudo apt-get update -qq
sudo apt-get install -y -qq xvfb x11-utils imagemagick > /dev/null
gh release download "$NEW" --repo skaldengine/skald --pattern "skald-*-linux-x86_64.tar.gz" --pattern SHA256SUMS \
    --dir "$FRESH_GIVE"
gh release download "$HUB" --repo skaldengine/hub --pattern "*-linux-x86_64.tar.gz" --dir "$FRESH_GIVE"
rm -f "$FRESH_GIVE"/skald-server-*
(cd "$FRESH_GIVE" && sha256sum --check --ignore-missing SHA256SUMS)
Xvfb :7 -screen 0 1600x900x24 -ac > "$place/xvfb.txt" 2>&1 &
code=0
python3 -u "$here/story.py" || code=$?
if [ -f "$FRESH_OUT/report.md" ]; then cat "$FRESH_OUT/report.md" >> "$GITHUB_STEP_SUMMARY"; fi
exit "$code"
