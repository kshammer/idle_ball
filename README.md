# Cosmic Pulse

A sleek Vaporwave vertical-climb idle game built with **Godot 4.5** and **Rust (`gdext`)**, designed for portrait mobile play (`1080×1920`) with a desktop portrait preview (`540×960`).

## Gameplay Loop

1. **Tap to Climb (Per-Bounce Charge Meter)** — Tap anywhere in the Vaporwave sky to spend a Pulse Charge and thrust your orb higher. When you stop clicking (or run out of Charge), the orb peaks at its apex and drops back down — landing pays out Energy scaled super-linearly by Peak Altitude and refills Charge to 100%.
2. **Vapor Trampoline** — Open the separate frosted-glass **Store** window to place an animated elastic neon trampoline underneath for perpetual idle bouncing plus momentum retention from high manual climbs.
3. **Auto-Thruster & Sky Scaling** — Unlock the **Auto-Thruster** to automatically fire mid-air Charge pulses while AFK, and scale **Pulse Thrust**, **Charge Cells**, **Impact Value**, and **Vapor Trampoline** as the camera follows your orb past the striped retro sun and into starry deep space.

## Architecture

- **`rust/idle_core`** — Pure-Rust simulation engine (zero Godot dependencies): real-meter vertical gravity Verlet physics, Per-Bounce Charge Meter, apex & record detection, super-linear peak-height landing payouts, damped trampoline spring + momentum retention, AFK Auto-Thruster, rolling energy/sec, altitude/big-number formatting, and versioned JSON save/load (v3).
- **`rust/idle_godot`** — Thin `gdext` (`godot` `0.5`, `api-4-5`) GDExtension exposing the `IdleSim` node to Godot.
- **`godot/`** — Godot 4.5 project with an altitude-reactive Vaporwave sunset/striped-sun/perspective-grid shader, camera-following sky renderer with streaming altitude markers and Best Record line, segmented Pulse Charge bar, procedural pentatonic audio synthesizer, compact glass HUD, separate Store modal window, and auto-save (`user://skyclimb_save.json`).

## Quick Start

```bash
./run.sh
```

`run.sh` builds the Rust GDExtension (`libidle_godot.so`), initializes the Godot cache if needed, and launches the portrait preview in Godot 4.5.

## Verification Commands

```bash
# Rust tests, clippy, and formatting
cargo test --manifest-path rust/Cargo.toml --offline
cargo clippy --manifest-path rust/Cargo.toml --all-targets --offline -- -D warnings
cargo fmt --manifest-path rust/Cargo.toml --all --check

# Godot 4.5 headless integration smoke test & scene boot check
.tools/godot4 --headless --path godot --script res://tests/smoke_test.gd
./run.sh --headless --quit-after 30
```
