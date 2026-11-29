#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
GODOT_BIN="$ROOT_DIR/.tools/godot4"
GODOT_DIR="$ROOT_DIR/godot"

echo "Building Rust GDExtension (idle_godot)..."
cargo build --manifest-path "$ROOT_DIR/rust/Cargo.toml" --offline

# On a fresh checkout (where godot/.godot/ is absent), register GDExtension & class_name cache first.
if [[ ! -f "$GODOT_DIR/.godot/extension_list.cfg" || ! -f "$GODOT_DIR/.godot/global_script_class_cache.cfg" ]]; then
  echo "Initializing Godot 4.5 project cache..."
  "$GODOT_BIN" --headless --path "$GODOT_DIR" --import --quit || true
  if [[ ! -f "$GODOT_DIR/.godot/extension_list.cfg" || ! -f "$GODOT_DIR/.godot/global_script_class_cache.cfg" ]]; then
    echo "Error: Failed to generate Godot project cache under $GODOT_DIR/.godot/" >&2
    exit 1
  fi
fi

echo "Launching Cosmic Pulse in Godot 4.5..."
exec "$GODOT_BIN" --path "$GODOT_DIR" "$@"
