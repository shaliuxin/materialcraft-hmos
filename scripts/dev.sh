#!/usr/bin/env bash
# Build, install and launch the native Rust HarmonyOS host.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
if [[ -f "$ROOT/scripts/dev.local.env" ]]; then source "$ROOT/scripts/dev.local.env"; fi
HDC="${MATERIALCRAFT_HDC:-/Applications/DevEco-Studio.app/Contents/sdk/default/openharmony/toolchains/hdc}"
HVIGOR="${MATERIALCRAFT_HVIGOR:-/Applications/DevEco-Studio.app/Contents/tools/hvigor/bin/hvigorw}"
OHPM="${MATERIALCRAFT_OHPM:-/Applications/DevEco-Studio.app/Contents/tools/ohpm/bin/ohpm}"
export DEVECO_SDK_HOME="${DEVECO_SDK_HOME:-/Applications/DevEco-Studio.app/Contents/sdk}"
export JAVA_HOME="${JAVA_HOME:-/Applications/DevEco-Studio.app/Contents/jbr/Contents/Home}"
export PATH="$JAVA_HOME/bin:/Applications/DevEco-Studio.app/Contents/tools/node/bin:$PATH"
BUNDLE="${MATERIALCRAFT_BUNDLE:-cn.shaliuxin.materialcraft}"
ABIS="${MATERIALCRAFT_ABIS:-arm64-v8a x86_64}"

triple_for() {
  case "$1" in
    arm64-v8a) echo aarch64-unknown-linux-ohos ;;
    x86_64) echo x86_64-unknown-linux-ohos ;;
    armeabi-v7a) echo armv7-unknown-linux-ohos ;;
    *) echo "Unknown ABI: $1" >&2; return 1 ;;
  esac
}

TARGETS=""
for abi in $ABIS; do TARGETS="$TARGETS $(triple_for "$abi")"; done

one_device() {
  local count
  count="$("$HDC" list targets | tr -d '\r' | awk 'NF && $0 != "[Empty]" {n++} END {print n+0}')"
  [[ "$count" == "1" ]] || { echo "Connect exactly one simulator/device ($count found)" >&2; exit 1; }
}

build() {
  MATERIALCRAFT_NATIVE_TARGETS="$TARGETS" "$ROOT/scripts/build_native.sh"
  cd "$ROOT"
  "$OHPM" install
  "$HVIGOR" assembleHap --mode module -p product=default -p buildMode=debug --no-daemon
  python3 "$ROOT/scripts/verify_native.py" "$ROOT/entry/build/default/outputs/default/entry-default-unsigned.hap" \
    --expected-bundle "$BUNDLE" --abis $ABIS
}

install() {
  one_device
  local hap="$ROOT/entry/build/default/outputs/default/entry-default-signed.hap"
  [[ -f "$hap" ]] || { echo 'Configure local debug signing in DevEco Studio' >&2; exit 1; }
  local result
  result="$("$HDC" install -r "$hap")"
  echo "$result"
  [[ "$result" == *'install bundle successfully'* ]] || exit 1
}

launch() {
  one_device
  "$HDC" shell aa force-stop "$BUNDLE" >/dev/null 2>&1 || true
  "$HDC" shell aa start -a EntryAbility -b "$BUNDLE"
}

case "${1:-run}" in
  build) build ;;
  run) build; install; launch ;;
  launch) launch ;;
  *) echo 'Usage: scripts/dev.sh [build|run|launch]' >&2; exit 2 ;;
esac
