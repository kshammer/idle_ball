# Cosmic Pulse

A sleek vertical bouncing-ball idle game built with **Godot 4.5** and **Rust (`gdext`)**, designed for portrait mobile play (`1080×1920`) with a desktop portrait preview (`540×960`).

## Gameplay Loop

1. **Tap to Bounce** — Start with a cosmic orb resting under gravity; click or tap anywhere to launch it upward and earn Energy.
2. **Cosmic Trampoline** — Open the **Store** window to place an animated elastic trampoline underneath for perpetual automatic bouncing.
3. **Force Box** — Unlock a glowing **Ceiling Barrier** (`Lv 1`) for rapid vertical ping-pong rebounds, then seal the **Full Box** (`Lv 2+`) for 4-wall cosmic ricochets and multiplier overdrive.
4. **Scale Up** — Upgrade *Pulse Value*, *Cosmic Trampoline*, *Force Box*, *Spawn Orb* (up to 24 orbs), and *Tap Impulse* from the separate frosted-glass Store window while your chamber keeps running live behind it.

## Architecture

- **`rust/idle_core`** — Pure-Rust simulation engine (zero Godot dependencies): sub-stepped vertical gravity physics, damped harmonic trampoline spring, ceiling & full-box collisions, 5 Store upgrades, rolling energy/sec, big-number formatting, and versioned JSON save/load (v2).
- **`rust/idle_godot`** — Thin `gdext` (`godot` `0.5`, `api-4-5`) GDExtension exposing the `IdleSim` node to Godot.
- **`godot/`** — Godot 4.5 project with the Cosmic Pulse indigo nebula shader, flexing trampoline & force-box arena renderer, procedural pentatonic audio synthesizer, compact glass HUD, separate frosted-glass Store modal window, and auto-save (`user://cosmic_pulse_save.json`).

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
