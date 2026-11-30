#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
RUST_MANIFEST="$ROOT_DIR/rust/Cargo.toml"
ANDROID_TARGET="aarch64-linux-android"
IOS_TARGET="aarch64-apple-ios"

TARGET="all"
CHECK_ONLY=0

while [[ $# -gt 0 ]]; do
  case "$1" in
    --target)
      TARGET="${2:-all}"
      shift 2
      ;;
    --check)
      CHECK_ONLY=1
      shift
      ;;
    -h|--help)
      echo "Usage: $0 [--target android|ios|all] [--check]"
      exit 0
      ;;
    *)
      echo "Unknown option: $1" >&2
      echo "Usage: $0 [--target android|ios|all] [--check]" >&2
      exit 1
      ;;
  esac
done

case "$TARGET" in
  android|ios|all) ;;
  *)
    echo "Invalid --target '$TARGET' (expected: android, ios, or all)" >&2
    exit 1
    ;;
esac

INSTALLED_TARGETS=""
if command -v rustup >/dev/null 2>&1; then
  INSTALLED_TARGETS="$(rustup target list --installed 2>/dev/null || true)"
fi

check_or_build_android() {
  local dest_dir="$ROOT_DIR/godot/bin/android"
  local dest_lib="$dest_dir/libidle_godot.android.release.arm64.so"
  local cmd="cargo build --manifest-path \"$RUST_MANIFEST\" --release --target $ANDROID_TARGET -p idle_godot"
  if [[ "$CHECK_ONLY" -eq 1 ]]; then
    if echo "$INSTALLED_TARGETS" | grep -qx "$ANDROID_TARGET"; then
      echo "[CHECK] Android target '$ANDROID_TARGET': INSTALLED"
    else
      echo "[CHECK] Android target '$ANDROID_TARGET': NOT INSTALLED (install via: rustup target add $ANDROID_TARGET)"
    fi
    echo "        Build command: $cmd"
    echo "        Artifact dest: $dest_lib"
    return 0
  fi

  if ! echo "$INSTALLED_TARGETS" | grep -qx "$ANDROID_TARGET"; then
    echo "Missing Rust target '$ANDROID_TARGET'. Run: rustup target add $ANDROID_TARGET" >&2
    exit 1
  fi
  cargo build --manifest-path "$RUST_MANIFEST" --release --target "$ANDROID_TARGET" -p idle_godot
  mkdir -p "$dest_dir"
  cp "$ROOT_DIR/rust/target/$ANDROID_TARGET/release/libidle_godot.so" "$dest_lib"
  echo "Built Android ARM64 library -> $dest_lib"
}

check_or_build_ios() {
  local dest_dir="$ROOT_DIR/godot/bin/ios"
  local dest_lib="$dest_dir/libidle_godot.ios.release.arm64.a"
  local cmd="cargo build --manifest-path \"$RUST_MANIFEST\" --release --target $IOS_TARGET -p idle_godot"
  if [[ "$CHECK_ONLY" -eq 1 ]]; then
    if echo "$INSTALLED_TARGETS" | grep -qx "$IOS_TARGET"; then
      echo "[CHECK] iOS target '$IOS_TARGET': INSTALLED"
    else
      echo "[CHECK] iOS target '$IOS_TARGET': NOT INSTALLED (install via: rustup target add $IOS_TARGET)"
    fi
    echo "        Build command: $cmd"
    echo "        Artifact dest: $dest_lib"
    return 0
  fi

  if ! echo "$INSTALLED_TARGETS" | grep -qx "$IOS_TARGET"; then
    echo "Missing Rust target '$IOS_TARGET'. Run: rustup target add $IOS_TARGET" >&2
    exit 1
  fi
  cargo build --manifest-path "$RUST_MANIFEST" --release --target "$IOS_TARGET" -p idle_godot
  mkdir -p "$dest_dir"
  cp "$ROOT_DIR/rust/target/$IOS_TARGET/release/libidle_godot.a" "$dest_lib"
  echo "Built iOS ARM64 library -> $dest_lib"
}

echo "Cosmic Pulse Mobile Packaging Helper (target=$TARGET, check_only=$CHECK_ONLY)"
if [[ "$TARGET" == "android" || "$TARGET" == "all" ]]; then
  check_or_build_android
fi
if [[ "$TARGET" == "ios" || "$TARGET" == "all" ]]; then
  check_or_build_ios
fi
echo "MOBILE_BUILD_CHECK_OK"
