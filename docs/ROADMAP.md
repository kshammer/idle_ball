# Cosmic Pulse — 40-Hour App Store Design & Iteration Log

## Vision & Target Experience
- **Target Playtime:** ~40 hours of real-time check-in play (3–4 short sessions/day over 1–2 weeks), culminating in a true endgame monument (*Astral Beacon* at `10Gm`) plus Endless Mode.
- **Core Aesthetic:** Sleek, lo-fi pastel Vaporwave — calm, zero scanlines, zero rapid vertical horizon bobbing, zero strobing, velvety polyphonic pentatonic synth audio.
- **Architecture:** Pure-Rust authoritative simulation (`rust/idle_core`, zero Godot deps) bridged via `gdext` (`rust/idle_godot`) into a mobile-portrait-ready Godot 4.5 frontend (`godot/`).

---

## Completed Foundation (M1–M5)
- **M1–M3:** Unlimited-sky vertical physics (`SkyClimb`), Per-Bounce Charge meter, Vapor Trampoline, Auto-Thruster, Booster Rocket, 9 Sky Zones (`0m` → `10Gm`), Horizon Shift Prestige, frosted-glass Store modal, click-free `HarmonicAudio`.
- **M4 (Physics, Camera & Eye Comfort):** Symmetric constant-per-arc parabolic gravity (`arc_gravity_for_peak`), coupled ~68ms harmonic trampoline dip (`trampoline_contact == trampoline_flex`), single-state zero-lag tracking camera locked to `_camera_alt_m` with hard framing bounds, cross-fading nested altimeter ruler, zero zoom pumping or moving horizontal stripes.
- **M5 (Active/Idle Depth & Cliff Rebalance):** Perfect Bounce timing (`★ PERFECT ×2 ★`), 16 Floating Sky Rings + Golden Prism Rings, Bounce Streaks (`1.0x → 6.0x`), Orbital Harvesters, Stage-2 Ignition (`@250m`), Kinetic Capacitor slingshots, Stage-3 Warp Core (`@10km`), Swappable Flight Cores (`Pulse` / `Harvester` / `Slam`), Bulk Buy (`×1/×10/MAX`), Prestige Auto-Buyer, 10 Permanent Milestones, Offline Earnings (`Save v5` w/ seamless `v4` migration), Ultra-Slow Shifting Biome Backdrop (`Ground Grid → Clouds → Curved Planet Arc → Lunar Crescent → Deep Nebula & Ringed Gas Giant`), and true ~10× progression cliffs with constant-energy pulses (`sqrt(v² + thrust²)`).

---

## Active 40-Hour App Store Roadmap

### Milestone 6 — Real-Time Check-In Loop (Act I → II Bridge) [DONE]
- [x] **Real-Time Research Lab (`10` timed projects, `5m → 8h` real wall-clock time):** Runs in background via Unix timestamps even when app is closed! Grants permanent multi-layer unlocks (*Cryo Thrusters*, *Offline Vault +4h*, *Lab Multiplexer*, *Prism Magnetics*, *Streak Stabilizer*, *Drone Overclock*, *Harmonic Resonance*, *Capacitor Tuning*, *Warp Cooling*, *Deep-Space Telemetry*).
- [x] **Rotating Cosmic Events (2-hour wall-clock cycle):** Calm ambient world states (*Solar Wind +35% Thrust*, *Meteor Shower 2× Slams*, *Prism Drift: Extra Golden Rings*, *Harmonic Tide +40% Energy*).
- [x] **Next-Goal Cliff Tracker:** Clean subtle one-line goal indicator in the top HUD showing your immediate next unlock or prestige target.
- [x] **Overdrive Boost & 2× Offline Claim Hooks:** Time-limited `+50% Overdrive` boost & `2×` offline earnings claim hook cleanly separated in Rust so Google Play / App Store Rewarded Ads or a one-time Cosmic Pass IAP can plug right in later.

### Milestone 7 — Act II & III Endgame (Cosmic Fold, Echo Orb, Challenges & Finale) [DONE]
- [x] **Cosmic Fold (2nd Prestige Layer at `1Mm+` → Void Prisms):** Resets Starlight Shards & runs to earn permanent **Void Prisms** & unlock 4 game-changing Relics:
  - **Echo Orb:** Spawns a serene translucent pastel twin orb bouncing in harmonic phase alongside the hero orb (+50%/lv Echo Energy on every bounce!).
  - **Chrono Lab:** Halves Research Lab durations per level.
  - **Infinite Streak:** Raises Bounce Streak cap by +30 bounces (+3.0× max combo) per level.
  - **Astral Headstart:** Keeps Trampoline + Auto-Thruster + Booster Rocket Lv 1 after every Horizon Shift & Cosmic Fold.
- [x] **6 Cosmic Challenges:** Optional rule-twist runs (*AFK Ascent*, *Heavy Gravity 2×*, *Pure Elastic*, *Precision Pulse*, *Freefall Sprint*, *Deep Orbit Trial*) rewarding permanent `+35%` to `+50%` Energy multipliers each.
- [x] **Astral Beacon Finale (`10Gm`):** 5-stage endgame monument culminating at `10Gm Infinite Vapor` with total playtime stats & victory screen.

### Milestone 8 — App Store Polish (Themes, Synth Packs, Haptics & Settings) [DONE]
- [x] **4 Calm Lo-Fi Color Themes:** *Twilight Vapor* (default), *Kyoto Sakura*, *Mint Cyber*, *Warm Amber* — selectable in Settings, smoothly tinting sky, sun, nebula, and horizon grid while keeping all eye-comfort guarantees.
- [x] **3 Harmonic Synth Instruments:** *Vapor Sine*, *Lo-Fi Rhodes*, *Dream Pad* + live master SFX volume control.
- [x] **Settings Modal & Mobile Polish:** Volume slider, Haptics toggle (`Input.vibrate_handheld` on Perfect Bounce / Slam), Base64 Export/Import Save Code backup, persistent `user://skyclimb_prefs.json`, and Lifetime Journey Stats panel.

### Milestone 9 — Tactile Rhythm, Starlight Comets, Daily Resonance & Core QA Hardening [DONE]
- [x] **Core QA Hardening & Economy Accuracy:** `fold_best_altitude` Cosmic Fold anti-exploit gate (preserved across Horizon Shift, reset on Cosmic Fold, seamless save migration), permanent `lifetime_bounces` & `lifetime_prestiges` stats, SI `Gm`/`Tm` altitude formatting across Rust & Godot, 20-second steady rolling EPS + arc-rate continuity, permanent global multiplier fairness in Offline Earnings, clean resets & safe `AstralHeadstart` inside Challenges, full thrust/cost readouts, actionable tab `★` badges, and combined Overdrive/Surge + Cosmic Event HUD banner.
- [x] **Rhythmic Perfect Bounce Mastery:** Widened `140ms` post-release grace, `85ms` pre-impact input buffer using closed-form `impact_eta_secs()` (even at 0 Charge while falling!) auto-firing via `StepOutput.triggered_pulses`, and a serene converging pastel-gold timing ring in `ArenaView`.
- [x] **Starlight Comets & Harmonic Surge:** Deterministic upper-sky collectible comets yielding *Starlight Cache* (60%), *2× Harmonic Surge* (25%, up to 120s), or *Chrono Spark* (15%, `-15m` active Lab or `75s` cache fallback), tappable without spending Pulse Charge, with pastel starburst & Cmaj9 harp arpeggio (`play_comet_chime()`).
- [x] **Daily Resonance Check-In Streak:** Forgiving 7-day check-in streak (48h grace gap) in the `LAB` tab awarding Energy, Overdrive, Starlight Shards, and Day-7 permanent Daily Mastery (`+10%` Energy/stack up to `2.0×`).
- [x] **Mobile Safe-Area Insets & Active Challenge Pill:** Dynamic notch/safe-area inset margins (`DisplayServer.get_display_safe_area()`, safely guarded in headless mode) and an unobtrusive playfield Trial status pill during active Cosmic Challenges.

### Milestone 10 — Cosmic Bounties, Unlockable Orb Skins & Trails, Atmospheric Zone Gates & App Store Services [DONE]
- [x] **Cosmic Bounties (Short-Session Contracts):** 3 always-active tier-gated non-duplicate contracts (*Land Bounces*, *Cross Sky Rings*, *Perfect Bounces*, *Catch Comets*, *Meteor Slams*, *Single-Climb Altitude*) in the `GOALS` tab with live progress, completion toasts, every-3rd-bounty `-10m Lab / +15m Overdrive` bonus, and permanent Bounty Mastery (`+5%` per 5 completed, up to `2.0×`).
- [x] **Unlockable Orb Skins & Harmonic Trail Styles:** 6 calm lo-fi pastel Orb Skins (*Vapor Pulse*, *Sakura Bloom*, *Prism Facet*, *Solar Halo*, *Void Eclipse*, *Astral Crown*) and 4 Harmonic Trail Styles (*Silk Ribbon*, *Starlight Beads*, *Prism Helix*, *Nebula Mist*) earned via progression milestones and equippable live in `SettingsWindow` with full persistence.
- [x] **Atmospheric Sky Zone Gates & Discovery Moments:** World-anchored delicate side-bracket Zone threshold markers (zero full-width stripes), calm expanding translucent Zone Discovery Halo (`max alpha 0.30`), and rising pentatonic discovery chord (`HarmonicAudio.play_zone_discovery()`).
- [x] **App Store Services & Cosmic Supporter Pack:** Headless-safe `store_services.gd` bridge for native Google Play Billing / StoreKit 2 & opt-in Rewarded Ads, wired to `Overdrive`, `2× Offline`, and the one-time *Cosmic Supporter Pack* (`+1` Lab slot, `24h` & ad-free `2×` offline earnings, instant access to all skins & trails).

### Milestone 11 — Aurora Thermal Updrafts, Starlight Constellations, Lo-Fi Ambient Soundscape & Mobile Packaging [DONE]
- [x] **Atmospheric Aurora Thermal Updrafts:** 6 fixed altitude sky current bands (`38m` → `620km`) granting smooth buoyant lift while climbing (`28%`, doubled to `56%` with *Vela*) and once-per-band-per-arc Energy bursts, rendered as serene vertical mint-lavender curtains (`alpha <= 0.16`, zero horizontal stripes) with rising harmonic fifth audio swells (`play_updraft_swell()`).
- [x] **Starlight Constellations (6 Permanent Build Synergies):** *Lyra* (every 3rd Perfect Bounce Harmonic Echo), *Cygnus* (auto-capture Starlight Comets at 75% flight), *Draco* (`1.5×+` Meteor Nova slam bonus + extra streak), *Vela* (2× Aurora Updraft lift & energy), *Orion* (4+ Sky Rings Prism Chain landing bonus), and *Cassiopeia* (`+25%` Drone EPS & `+25%` Horizon Shift Shards) — permanent across both Horizon Shifts & Cosmic Folds inside the `PRESTIGE` tab.
- [x] **Procedural Lo-Fi Ambient Pad & Organic Rhythm Cue:** Ultra-soft click-free breathing C3/G3/D4 drone synthesized inside `HarmonicAudio` with altitude-reactive shimmer and `SettingsWindow` toggle (`ambient_enabled` persisted), plus a one-time calm golden micro-hint (`"TAP ON GOLD RING FOR PERFECT ×2"`) that disappears forever after 2 Perfect Bounces.
- [x] **Mobile App Store Release Packaging:** Custom lo-fi pastel Vaporwave vector app icon (`godot/icon.svg`), configured splash screen in `project.godot`, Android/iOS ARM64 library entries in `idle_ball.gdextension`, and executable `scripts/build_mobile.sh` cross-compile helper (`--target android|ios|all --check`).

### Milestone 12 — Anti-Nausea Steady Camera, Store Filters, Full Bugfix Sweep & Mobile Typography Polish [DONE]
- [x] **Ground-Anchored Steady-Window Anti-Nausea Camera & Reduced Motion:** Permanently grounded camera (`_camera_alt_m == 0.0`) with strictly non-pumping adaptive altitude envelope, zero descent zoom-pumping, static stars/horizon, and a `REDUCED MOTION` toggle in `SettingsWindow` wired to both `ArenaView` and `cosmic_backdrop.gdshader`.
- [x] **Store Filter Bar, Flight Core Frame & Scroll/Interaction Fixes:** Dedicated `ALL | AFFORDABLE | FLIGHT | ROCKETS | IDLE` filter pills in `UPGRADES`, visually framed `FLIGHT CORE LOADOUT` box, `ALL | ACTIONABLE` toggles in `LAB` and `GOALS`, disabled `"DONE ★"` state for completed Cosmic Challenges, and `MOUSE_FILTER_PASS` / `MOUSE_FILTER_IGNORE` scroll-container touch-drag fixes.
- [x] **Unified Mobile Typography, Touch-Target & Theme Style Pass (`ui_style.gd`):** MSDF + subpixel font rendering in `project.godot`, unified `FontVariation` weight/tracking hierarchy (`Regular`, `Semibold`, `Bold`, `Tracked`), strict `22px` mobile type floor (`22px → 80px` on `1080×1920`), generous `64–106px` mobile touch targets, 2-column cosmetic grids, theme-aware calm lo-fi pastel glass palettes across all 4 themes, custom slim pastel scrollbars & touch-friendly `HSlider` grabber, safe-area inset propagation into Store & Settings modals, larger `80px` Starlight Comet hit radius, and crisp high-DPI `ArenaView` canvas typography.

### Milestone 12.5 — Comfort v2: Nausea & Headache Root-Cause Fixes [DONE]
- [x] **Comfort framing:** View span = 2.2× predicted ballistic peak (ball peaks near mid-screen instead of filling 82% of the playfield); measured max on-screen orb speed dropped from ~3650 px/s to ~435 px/s.
- [x] **Discrete zoom steps:** Continuous zoom breathing replaced by eased 1.4s log-space steps (zoom-in only after 4 consecutive much-lower arcs); popups & peak banners pinned to screen space so zooms never slide them.
- [x] **Steady HUD digits:** Tabular (`tnum`) figures across all `UIStyle` fonts; Energy / EPS / ALT refresh at 5 Hz instead of every frame.
- [x] **Soft landings:** Trampoline sag 64→32 px with low-pass cushioning, squash clamped to 0.90–1.12, softer ripples/thruster rings, one combined popup per bounce/pulse.
- [x] **No looming, less constant motion:** Static fading zone halo (no expanding ring), slower/smaller ribbon & updraft sway, no plume flicker, gentler tap-prompt pulse.
- [x] **Idle Calm & defaults:** After 20s without a tap the trail shortens and sway fades; Reduced Motion now ON by default (one-time `comfort_v2` prefs migration). New `tests/comfort_test.gd` regression probe.

### Milestone 13 — Live Store Submission & Post-Launch Telemetry (Future)
- [ ] **Signed Release Builds:** Run `scripts/build_mobile.sh --target android|ios` on release CI / macOS Xcode runners and export signed Android AAB & iOS IPA bundles.
- [ ] **Store Listing & Privacy Manifest:** App Store screenshots, privacy policy manifest, and store review submission.

---

## Monetization Architecture (Ethical, Zero Pay-to-Win)
1. **Cosmic Supporter Pack ($3.99–$4.99 one-time IAP):** Permanent ad-free 2× Offline Claim, 24h Offline Cap, +1 Research Lab Slot, and instant access to all cosmetic themes/synths.
2. **Opt-In Rewarded Ads (never forced):** 2× Welcome Back Offline Earnings; +2h of `+50% Overdrive Energy` (stackable up to 8h).
3. **Export Targets (Future Packaging):** Android AAB (`aarch64-linux-android` + Godot Android export template) and iOS Xcode export (`aarch64-apple-ios`).
