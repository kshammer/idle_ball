# Cosmic Pulse

A sleek lo-fi Vaporwave vertical-climb idle game built with **Godot 4.5** and **Rust (`gdext`)**, designed for portrait mobile play (`1080×1920`) with a desktop portrait preview (`540×960`).

## Gameplay & Scaling Loop

1. **Tap to Climb (Per-Bounce Charge Meter)** — Tap anywhere in the Vaporwave sky to spend a Pulse Charge and thrust your orb higher. When you stop clicking (or run out of Charge), the orb peaks and plummets back down faster the higher you climbed — landing pays out Energy scaled super-linearly by Peak Altitude and refills Charge to 100%.
2. **Elastic Vapor Trampoline** — Unlock the animated neon trampoline in the Store: the orb rides the flexing band downward with elastic squash-and-stretch before catapulting skyward, retaining momentum from high manual climbs while maintaining an upgradable idle bounce baseline.
3. **Auto-Thruster & Booster Rocket** — Unlock the **Auto-Thruster** for hands-free mid-air Charge pulses and the **Booster Rocket** for automatic high-G plasma burns right off every launch/rebound.
4. **Sky Zones & Meteor Re-Entry Slam** — Cross altitude milestones (`50m` Sunset Cloudline → `250m` Violet Stratosphere → `1km` Low Synth Orbit → `10km` → `100km` → `1,000km` → `100,000km` → `10M km`) for permanent global Energy multipliers, while high-speed drops build a **Meteor Re-Entry** aura that multiplies landing Energy and supercharges trampoline launches.
5. **Horizon Shift (Prestige)** — Once you break `500m`, open the **Store → Prestige** tab to earn **Starlight Shards** and buy permanent exponential multipliers (*Warp Drive*, *Astral Harvest*, *Hyper-Charge*, *Meteor Core*).

## Architecture

- **`rust/idle_core`** — Pure-Rust simulation engine (zero Godot dependencies): real-meter vertical gravity Velocity-Verlet physics with altitude-scaled falling gravity, elastic trampoline catch/catapult spring, Per-Bounce Charge Meter, Automatic Booster Rocket, 9 Sky Zones, Meteor Slam, Horizon Shift Prestige, and versioned JSON save/load (v4).
- **`rust/idle_godot`** — Thin `gdext` (`godot` `0.5`, `api-4-5`) GDExtension exposing `IdleSim` to Godot.
- **`godot/`** — Godot 4.5 project with a calm lo-fi Vaporwave sunset/striped-sun/perspective-grid shader, steady camera sky renderer with squash-and-stretch orb, rocket plumes, meteor slipstream, zone milestone toasts, segmented Pulse Charge bar, click-free pentatonic audio synth, compact glass HUD, 2-tab Store (`UPGRADES | PRESTIGE`), and auto-save (`user://skyclimb_save.json`).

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
