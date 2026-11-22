#!/usr/bin/env bash
# Build the HarmonyOS native libraries (both ARM and x86_64) before hvigor/CMake.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
if [[ -f "$ROOT/scripts/dev.local.env" ]]; then source "$ROOT/scripts/dev.local.env"; fi
BASE_SDK="${MATERIALCRAFT_NATIVE_SDK:-${DEVECO_SDK_HOME:-/Applications/DevEco-Studio.app/Contents/sdk}}"
SDK="$BASE_SDK/default/openharmony/native"
# CI SDK locations may already point at openharmony, or at its native directory.
if [[ ! -d "$SDK/llvm" ]]; then
  for candidate in "$BASE_SDK/openharmony/native" "$BASE_SDK/native" "$BASE_SDK" "$BASE_SDK/default/native"; do
    if [[ -d "$candidate/llvm" && -d "$candidate/sysroot" ]]; then SDK="$candidate"; break; fi
  done
fi
[[ -x "$SDK/llvm/bin/clang" ]] || { echo "HarmonyOS native SDK not found: $SDK" >&2; exit 1; }
TARGETS="${MATERIALCRAFT_NATIVE_TARGETS:-aarch64-unknown-linux-ohos x86_64-unknown-linux-ohos}"
PROFILE="${MATERIALCRAFT_RUST_PROFILE:-release}"
HAP_VERSION="${MATERIALCRAFT_HAP_VERSION:-$(python3 - "$ROOT/AppScope/app.json5" <<'PYVERSION'
import json
import sys

with open(sys.argv[1], encoding="utf-8") as f:
    print(json.load(f)["app"]["versionName"])
PYVERSION
)}"
[[ "$HAP_VERSION" =~ ^[0-9]+(\.[0-9]+){1,3}$ ]] || { echo "Invalid HAP version: $HAP_VERSION" >&2; exit 2; }
ARGS=()
case "$PROFILE" in release) ARGS+=(--release);; debug) ARGS+=(--profile dev);; *) echo 'Profile must be release or debug' >&2; exit 2;; esac

# Windows-vs-Unix compiler selection.
# On Windows the `<triple>-clang` wrappers are Unix shell scripts (magic 23 21 2f 62) and cannot be
# executed; use clang.exe (PE, magic 4d 5a) plus an explicit --target flag instead. cc-rs appends
# `--target=<triple>` automatically from the CC_<triple> variable name, and rustc needs the linker
# wrapper to forward --target too, so a small shim script is generated per triple.
# NOTE: cc-rs probes HOST_<ENV> (e.g. HOST_CC) BEFORE CC_<TARGET>, so the shim must be exported under
# both names or cc-rs falls back to the system `cc` which does not exist on Windows.
case "$(uname -s)" in
  MINGW*|MSYS*|CYGWIN*)
    IS_WINDOWS=1 ;;
  *)
    IS_WINDOWS=0 ;;
esac

if [[ "$IS_WINDOWS" == "1" ]]; then
  SHIM_DIR="$ROOT/native/rust/.linkers"
  mkdir -p "$SHIM_DIR"
  CLANG="$SDK/llvm/bin/clang.exe"
  [[ -x "$CLANG" ]] || { echo "clang.exe not found: $CLANG" >&2; exit 1; }
  # Verify it is a real PE binary, not a shell wrapper.
  magic="$(head -c4 "$CLANG" | xxd -p)"
  [[ "$magic" == "4d5a"* ]] || { echo "Not a Windows executable (magic $magic): $CLANG" >&2; exit 1; }
fi

for target in $TARGETS; do
  case "$target" in
    aarch64-unknown-linux-ohos|x86_64-unknown-linux-ohos|armv7-unknown-linux-ohos) ;;
    *) echo "Unsupported target: $target" >&2; exit 2;;
  esac
  [[ -d "$(rustc --print sysroot)/lib/rustlib/$target" ]] || { echo "Install target with: rustup target add $target" >&2; exit 1; }
  suffix="${target//-/_}"
  upper="$(printf '%s' "$suffix" | tr '[:lower:]' '[:upper:]')"
  if [[ "$IS_WINDOWS" == "1" ]]; then
    # Linker shim: clang.exe --target=<triple> <args>
    # cc-rs/rustc spawn the compiler through Windows CreateProcess, which only resolves executables
    # registered via PATHEXT (.cmd/.bat/.exe). A .sh shim fails with "os error 193"; emit a .cmd
    # that CreateProcess can launch. Keep the .sh around for any shell-driven invocation too.
    # IMPORTANT: convert the clang.exe path to Windows form (cygpath -w) so CreateProcess can open
    # it — a POSIX path like "/c/Program Files/..." fails with "system cannot find the path".
    CLANG_WIN="$(cygpath -w "$CLANG")"
    shim_sh="$SHIM_DIR/$target-clang.sh"
    shim_cmd="$SHIM_DIR/$target-clang.cmd"
    printf '#!/usr/bin/env bash\nexec "%s" --target=%s "$@"\n' "$CLANG" "$target" > "$shim_sh"
    chmod +x "$shim_sh"
    printf '@echo off\r\n"%s" --target=%s %%*\r\n' "$CLANG_WIN" "$target" > "$shim_cmd"
    compiler="$shim_cmd"
    # HOST_CC / HOST_AR must come BEFORE CC_<triple> in the env order because cc-rs probes them first.
    env "HOST_CC=$compiler" "HOST_AR=$SDK/llvm/bin/llvm-ar" \
        "CC_${suffix}=$compiler" "AR_${suffix}=$SDK/llvm/bin/llvm-ar" \
        "CARGO_TARGET_${upper}_LINKER=$compiler" \
        "MATERIALCRAFT_HAP_VERSION=$HAP_VERSION" \
        cargo build --locked --manifest-path "$ROOT/native/rust/Cargo.toml" --target "$target" "${ARGS[@]}"
  else
    compiler="$SDK/llvm/bin/$target-clang"
    env "CC_${suffix}=$compiler" "AR_${suffix}=$SDK/llvm/bin/llvm-ar" \
        "CARGO_TARGET_${upper}_LINKER=$compiler" \
        "MATERIALCRAFT_HAP_VERSION=$HAP_VERSION" \
        cargo build --locked --manifest-path "$ROOT/native/rust/Cargo.toml" --target "$target" "${ARGS[@]}"
  fi
done
echo "Native build complete for: $TARGETS"
