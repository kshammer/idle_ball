//! Pure-Rust simulation engine for Cosmic Pulse (zero Godot dependencies).

pub mod economy;
pub mod format;
pub mod physics;
pub mod save;

pub use economy::{BASE_MAX_CHARGE, UpgradeId, UpgradeView};
pub use format::{format_altitude, format_number, format_rate};
pub use physics::{
    ChamberMode, FALL_GRAVITY_ALTITUDE_SCALE, GRAVITY, LandingEvent, OrbState, PeakEvent,
    PulseEvent, StepOutput, effective_gravity,
};
pub use save::{SAVE_VERSION, SaveData};

use economy::{RollingEps, UpgradeState};
use physics::{SkyClimbParams, step_sky_climb};

/// Pure-Rust simulation facade for the Cosmic Pulse unlimited-sky vertical bounce idle game.
#[derive(Debug, Clone)]
pub struct Simulation {
    chamber_mode: ChamberMode,
    energy: f64,
    total_energy: f64,
    total_bounces: u64,
    upgrades: UpgradeState,
    orb: OrbState,
    eps: RollingEps,
    trampoline_flex: f32,
    trampoline_flex_vel: f32,
    peak_emitted_this_arc: bool,
    auto_pulse_cooldown: f64,
}

impl Simulation {
    /// Creates a fresh simulation with the hero orb resting at `0.0m` and full base Charge.
    pub fn new() -> Self {
        Self {
            chamber_mode: ChamberMode::SkyClimb,
            energy: 0.0,
            total_energy: 0.0,
            total_bounces: 0,
            upgrades: UpgradeState::default(),
            orb: OrbState::default(),
            eps: RollingEps::default(),
            trampoline_flex: 0.0,
            trampoline_flex_vel: 0.0,
            peak_emitted_this_arc: false,
            auto_pulse_cooldown: 0.0,
        }
    }

    /// Advances physics, auto-thruster pulses, trampoline spring, and rolling EPS by `dt` seconds.
    ///
    /// Non-finite or non-positive `dt` is ignored; values above `0.1` are clamped.
    pub fn step(&mut self, dt: f32) -> StepOutput {
        if !dt.is_finite() || dt <= 0.0 {
            return StepOutput::default();
        }
        let dt = dt.clamp(0.0, 0.1);
        self.eps.advance(dt);

        let mut auto_pulses = Vec::new();
        if self.upgrades.auto_pulse >= 1 {
            self.auto_pulse_cooldown = (self.auto_pulse_cooldown - dt as f64).max(0.0);
            if self.auto_pulse_cooldown <= 0.0 && self.orb.charge >= 1.0 {
                auto_pulses.push(self.fire_pulse(true));
                self.auto_pulse_cooldown = self.upgrades.auto_pulse_interval();
            }
        }

        let params = SkyClimbParams {
            trampoline_level: self.upgrades.trampoline,
            trampoline_base_launch_speed: self.upgrades.trampoline_base_launch_speed(),
            trampoline_retention: self.upgrades.trampoline_retention(),
            trampoline_multiplier: self.upgrades.trampoline_multiplier(),
            impact_base_value: self.upgrades.impact_base_value(),
        };

        let (landings, peaks) = match self.chamber_mode {
            ChamberMode::SkyClimb => step_sky_climb(
                &mut self.orb,
                dt,
                params,
                &mut self.peak_emitted_this_arc,
                &mut self.trampoline_flex,
                &mut self.trampoline_flex_vel,
            ),
        };

        for landing in &landings {
            self.energy += landing.energy_gained;
            self.total_energy += landing.energy_gained;
            self.total_bounces = self.total_bounces.saturating_add(1);
            self.eps.record(landing.energy_gained);
        }

        StepOutput {
            landings,
            peaks,
            auto_pulses,
        }
    }

    /// Spends 1 Charge to boost the orb upward and award immediate pulse energy.
    pub fn tap(&mut self) -> PulseEvent {
        if self.orb.charge < 1.0 {
            return PulseEvent {
                altitude: self.orb.altitude,
                energy_gained: 0.0,
                is_auto: false,
                charge_remaining: self.orb.charge,
                succeeded: false,
            };
        }
        self.fire_pulse(false)
    }

    fn fire_pulse(&mut self, is_auto: bool) -> PulseEvent {
        self.orb.charge = (self.orb.charge - 1.0).max(0.0);
        let thrust = self.upgrades.tap_launch_speed();
        if self.orb.velocity_y <= 0.0 {
            self.orb.velocity_y = thrust;
        } else {
            self.orb.velocity_y += thrust * 0.68;
        }

        let pulse_energy = (self.upgrades.impact_base_value() * 0.25).max(0.25);
        self.energy += pulse_energy;
        self.total_energy += pulse_energy;
        self.eps.record(pulse_energy);

        self.orb.flash = 0.9;
        self.orb.boost = (self.orb.boost + 0.65).min(1.5);
        self.peak_emitted_this_arc = false;

        PulseEvent {
            altitude: self.orb.altitude,
            energy_gained: pulse_energy,
            is_auto,
            charge_remaining: self.orb.charge,
            succeeded: true,
        }
    }

    /// Attempts to purchase one level of `id`, returning `true` on success.
    pub fn buy_upgrade(&mut self, id: UpgradeId) -> bool {
        if !self.upgrades.can_afford(id, self.energy) {
            return false;
        }
        let cost = self.upgrades.cost(id);
        let old_level = self.upgrades.level(id);

        self.energy -= cost;
        self.upgrades.increment(id);

        match id {
            UpgradeId::Trampoline => {
                if old_level == 0 && self.orb.altitude <= 0.0 && self.orb.velocity_y <= 0.0 {
                    self.orb.velocity_y = self.upgrades.trampoline_base_launch_speed();
                    self.orb.flash = 1.0;
                    self.trampoline_flex_vel += 6.5;
                }
            }
            UpgradeId::PulseCharge => {
                self.orb.max_charge = self.upgrades.max_charge();
                self.orb.charge = (self.orb.charge + 1.0).min(self.orb.max_charge as f64);
            }
            UpgradeId::TapThrust | UpgradeId::ImpactValue | UpgradeId::AutoPulse => {}
        }

        true
    }

    /// Returns the current state of the hero orb.
    pub fn orb(&self) -> &OrbState {
        &self.orb
    }

    /// Current spendable energy.
    pub fn energy(&self) -> f64 {
        self.energy
    }

    /// Lifetime energy earned.
    pub fn total_energy(&self) -> f64 {
        self.total_energy
    }

    /// Lifetime landings recorded.
    pub fn total_bounces(&self) -> u64 {
        self.total_bounces
    }

    /// Rolling 5-second energy-per-second rate.
    pub fn energy_per_sec(&self) -> f64 {
        self.eps.rate()
    }

    /// Active chamber physics mode.
    pub fn chamber_mode(&self) -> ChamberMode {
        self.chamber_mode
    }

    /// Current Vapor Trampoline upgrade level.
    pub fn trampoline_level(&self) -> u32 {
        self.upgrades.trampoline
    }

    /// Signed damped spring displacement of the trampoline (positive = downward flex).
    pub fn trampoline_flex(&self) -> f32 {
        self.trampoline_flex
    }

    /// Current Auto-Thruster upgrade level.
    pub fn auto_pulse_level(&self) -> u32 {
        self.upgrades.auto_pulse
    }

    /// Number of upgrades currently affordable and not maxed.
    pub fn affordable_upgrade_count(&self) -> u32 {
        UpgradeId::ALL
            .iter()
            .filter(|&&id| self.upgrades.can_afford(id, self.energy))
            .count() as u32
    }

    /// Returns UI snapshots for all upgrades in canonical order.
    pub fn upgrades(&self) -> Vec<UpgradeView> {
        UpgradeId::ALL
            .iter()
            .map(|&id| self.upgrades.view(id, self.energy))
            .collect()
    }

    /// Serializes persistent state into versioned JSON.
    pub fn to_save_json(&self) -> Result<String, String> {
        let payload = SaveData {
            version: SAVE_VERSION,
            chamber_mode: self.chamber_mode,
            energy: self.energy,
            total_energy: self.total_energy,
            total_bounces: self.total_bounces,
            best_altitude: self.orb.best_altitude,
            trampoline: self.upgrades.trampoline,
            tap_thrust: self.upgrades.tap_thrust,
            pulse_charge: self.upgrades.pulse_charge,
            impact_value: self.upgrades.impact_value,
            auto_pulse: self.upgrades.auto_pulse,
        };
        payload.to_json()
    }

    /// Restores a simulation from versioned JSON, returning an error on invalid input.
    pub fn from_save_json(json: &str) -> Result<Self, String> {
        let data = SaveData::from_json(json)?;
        let upgrades = UpgradeState {
            trampoline: data.trampoline,
            tap_thrust: data.tap_thrust,
            pulse_charge: data.pulse_charge,
            impact_value: data.impact_value,
            auto_pulse: data.auto_pulse,
        };

        let max_charge = upgrades.max_charge();
        let velocity_y = if upgrades.trampoline >= 1 {
            upgrades.trampoline_base_launch_speed()
        } else {
            0.0
        };

        Ok(Self {
            chamber_mode: data.chamber_mode,
            energy: data.energy,
            total_energy: data.total_energy,
            total_bounces: data.total_bounces,
            upgrades,
            orb: OrbState {
                altitude: 0.0,
                velocity_y,
                charge: max_charge as f64,
                max_charge,
                current_peak: 0.0,
                best_altitude: data.best_altitude,
                flash: 0.0,
                boost: 0.0,
            },
            eps: RollingEps::default(),
            trampoline_flex: 0.0,
            trampoline_flex_vel: 0.0,
            peak_emitted_this_arc: false,
            auto_pulse_cooldown: 0.0,
        })
    }

    /// Restores from save JSON or falls back to a fresh default simulation on error.
    pub fn load_or_default(json: &str) -> Self {
        Self::from_save_json(json).unwrap_or_default()
    }

    /// Resets the simulation back to its initial state.
    pub fn reset(&mut self) {
        *self = Self::new();
    }
}

impl Default for Simulation {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seed_energy(sim: &mut Simulation, amount: f64) {
        sim.energy += amount;
        sim.total_energy += amount;
    }

    #[test]
    fn initial_state_and_idle_rest_without_taps() {
        let mut sim = Simulation::default();
        assert_eq!(sim.chamber_mode(), ChamberMode::SkyClimb);
        assert_eq!(sim.energy(), 0.0);
        assert_eq!(sim.total_energy(), 0.0);
        assert_eq!(sim.total_bounces(), 0);
        assert_eq!(sim.energy_per_sec(), 0.0);
        assert_eq!(sim.trampoline_level(), 0);
        assert_eq!(sim.trampoline_flex(), 0.0);
        assert_eq!(sim.auto_pulse_level(), 0);
        assert_eq!(sim.affordable_upgrade_count(), 0);

        let orb = sim.orb();
        assert_eq!(orb.altitude, 0.0);
        assert_eq!(orb.velocity_y, 0.0);
        assert_eq!(orb.charge, 4.0);
        assert_eq!(orb.max_charge, BASE_MAX_CHARGE);
        assert_eq!(orb.current_peak, 0.0);
        assert_eq!(orb.best_altitude, 0.0);

        for id in UpgradeId::ALL {
            assert_eq!(UpgradeId::from_key(id.as_key()), Some(id));
        }
        assert_eq!(UpgradeId::from_key("unknown"), None);
        assert_eq!(UpgradeId::from_key("enclosure"), None);
        assert_eq!(UpgradeId::from_key("spawn_ball"), None);

        // Stepping 5s without taps produces 0 landings and 0 energy.
        for _ in 0..300 {
            let out = sim.step(1.0 / 60.0);
            assert!(out.landings.is_empty());
            assert!(out.peaks.is_empty());
            assert!(out.auto_pulses.is_empty());
        }
        assert_eq!(sim.total_bounces(), 0);
        assert_eq!(sim.energy(), 0.0);
        assert_eq!(sim.orb().altitude, 0.0);
        assert_eq!(sim.orb().velocity_y, 0.0);

        // Ignores NaN / negative dt without mutating state.
        let before = *sim.orb();
        assert_eq!(sim.step(f32::NAN), StepOutput::default());
        assert_eq!(sim.step(-0.5), StepOutput::default());
        assert_eq!(*sim.orb(), before);
    }

    #[test]
    fn per_bounce_charge_limit_and_fifth_tap_rejected() {
        let mut sim = Simulation::new();

        let p1 = sim.tap();
        assert!(p1.succeeded);
        assert!(!p1.is_auto);
        assert_eq!(p1.charge_remaining, 3.0);
        assert!((p1.energy_gained - 0.25).abs() < 1e-9);
        let vy1 = sim.orb().velocity_y;
        assert!((vy1 - 14.5).abs() < 1e-9);

        let p2 = sim.tap();
        assert!(p2.succeeded);
        assert_eq!(p2.charge_remaining, 2.0);
        let vy2 = sim.orb().velocity_y;
        assert!(vy2 > vy1);

        sim.step(1.0 / 60.0);
        let p3 = sim.tap();
        assert!(p3.succeeded);
        assert_eq!(p3.charge_remaining, 1.0);
        let vy3 = sim.orb().velocity_y;
        assert!(vy3 > vy2 - GRAVITY * (1.0 / 60.0));

        let p4 = sim.tap();
        assert!(p4.succeeded);
        assert_eq!(p4.charge_remaining, 0.0);
        let vy4 = sim.orb().velocity_y;
        assert!(vy4 > vy3);

        let energy_after_4 = sim.energy();
        // 5th tap while airborne must fail and not boost or grant energy.
        let p5 = sim.tap();
        assert!(!p5.succeeded);
        assert_eq!(p5.energy_gained, 0.0);
        assert_eq!(p5.charge_remaining, 0.0);
        assert_eq!(sim.orb().velocity_y, vy4);
        assert_eq!(sim.energy(), energy_after_4);
    }

    #[test]
    fn apex_landing_payout_charge_refill_and_settle() {
        let mut sim = Simulation::new();
        for _ in 0..4 {
            assert!(sim.tap().succeeded);
        }
        let pulse_energy = sim.energy();
        assert!((pulse_energy - 1.0).abs() < 1e-9);

        let mut peaks = Vec::new();
        let mut landings = Vec::new();
        for _ in 0..400 {
            let out = sim.step(1.0 / 60.0);
            peaks.extend(out.peaks);
            landings.extend(out.landings);
        }

        assert_eq!(peaks.len(), 1);
        assert!(peaks[0].is_new_record);
        assert!(peaks[0].altitude > 30.0);

        assert_eq!(landings.len(), 1);
        assert!(!landings[0].used_trampoline);
        assert!((landings[0].peak_altitude - peaks[0].altitude).abs() < 1e-6);
        assert!(landings[0].impact_speed > 35.0);

        let expected_factor = (landings[0].peak_altitude / 2.5).max(0.4).powf(1.32);
        assert!((landings[0].energy_gained - expected_factor).abs() < 1e-9);
        assert!((sim.energy() - (pulse_energy + landings[0].energy_gained)).abs() < 1e-9);

        // Charge refills to max_charge and orb settles cleanly at 0.0m.
        assert_eq!(sim.total_bounces(), 1);
        assert_eq!(sim.orb().charge, sim.orb().max_charge as f64);
        assert_eq!(sim.orb().altitude, 0.0);
        assert_eq!(sim.orb().velocity_y, 0.0);
        assert_eq!(sim.orb().current_peak, 0.0);
        assert!((sim.orb().best_altitude - peaks[0].altitude).abs() < 1e-9);
    }

    #[test]
    fn higher_peak_earns_superlinear_energy_per_meter() {
        let run_taps = |taps: usize| -> (f64, f64, f64) {
            let mut sim = Simulation::new();
            for _ in 0..taps {
                assert!(sim.tap().succeeded);
            }
            let mut landing = None;
            for _ in 0..400 {
                let out = sim.step(1.0 / 60.0);
                if let Some(ev) = out.landings.first() {
                    landing = Some(*ev);
                }
            }
            let ev = landing.expect("orb should land");
            (ev.peak_altitude, ev.energy_gained, sim.energy())
        };

        let (peak1, land_e1, total_e1) = run_taps(1);
        let (peak4, land_e4, total_e4) = run_taps(4);

        assert!(peak4 > peak1 * 5.0);
        assert!(
            land_e4 / peak4 > land_e1 / peak1,
            "expected super-linear landing energy per meter: 4-tap={} vs 1-tap={}",
            land_e4 / peak4,
            land_e1 / peak1
        );
        assert!(
            total_e4 / peak4 > total_e1 / peak1,
            "expected super-linear total energy per meter: 4-tap={} vs 1-tap={}",
            total_e4 / peak4,
            total_e1 / peak1
        );
    }

    #[test]
    fn trampoline_unlock_launches_bounces_perpetually_flexes_and_retains_momentum() {
        let mut sim = Simulation::new();
        seed_energy(&mut sim, 20.0);

        let tramp_v0 = sim
            .upgrades()
            .into_iter()
            .find(|v| v.id == UpgradeId::Trampoline)
            .unwrap();
        assert!(tramp_v0.is_unlock);
        assert_eq!(tramp_v0.effect_label, "Unlock Auto-Bounce");
        assert!(tramp_v0.can_afford);

        assert!(sim.buy_upgrade(UpgradeId::Trampoline));
        assert_eq!(sim.trampoline_level(), 1);
        assert!((sim.orb().velocity_y - 16.0).abs() < 1e-9);

        let tramp_v1 = sim
            .upgrades()
            .into_iter()
            .find(|v| v.id == UpgradeId::Trampoline)
            .unwrap();
        assert!(!tramp_v1.is_unlock);
        assert_eq!(tramp_v1.effect_label, "Idle 4.6m • 68% keep");

        // Run 16s with zero manual taps: perpetual bounces + spring flex activity.
        let mut saw_positive_flex = false;
        let mut saw_negative_flex = false;
        let mut landings = Vec::new();
        for _ in 0..960 {
            let out = sim.step(1.0 / 60.0);
            for l in out.landings {
                assert!(l.used_trampoline);
                landings.push(l);
            }
            let flex = sim.trampoline_flex();
            if flex > 0.05 {
                saw_positive_flex = true;
            }
            if flex < -0.001 {
                saw_negative_flex = true;
            }
        }
        assert!(landings.len() >= 10);
        assert!(saw_positive_flex);
        assert!(saw_negative_flex);
        assert!(sim.energy_per_sec() > 0.0);

        // Idle baseline height for Lv 1: 16^2 / (2 * 28) = 4.5714m.
        let idle_h = (16.0_f64 * 16.0) / (2.0 * GRAVITY);

        // Now actively 4-tap-climb and verify momentum retention carries over to subsequent bounces
        // before gradually settling back toward the idle baseline.
        for _ in 0..4 {
            assert!(sim.tap().succeeded);
        }
        let mut post_climb_peaks = Vec::new();
        for _ in 0..900 {
            let out = sim.step(1.0 / 60.0);
            for l in out.landings {
                post_climb_peaks.push(l.peak_altitude);
            }
        }
        assert!(post_climb_peaks.len() >= 4);
        assert!(post_climb_peaks[0] > 20.0);
        // Second bounce retains 68% speed -> ~46% height of the big climb (still well above idle_h).
        assert!(
            post_climb_peaks[1] > idle_h + 2.0,
            "expected retained momentum on second bounce, got {} vs idle {idle_h}",
            post_climb_peaks[1]
        );
        // Eventually settles back down to the idle baseline.
        let last_peak = *post_climb_peaks.last().unwrap();
        assert!(
            (last_peak - idle_h).abs() < 0.25,
            "expected settle near idle baseline {idle_h}, got {last_peak}"
        );
    }

    #[test]
    fn auto_pulse_unlock_climbs_higher_while_afk() {
        let mut sim = Simulation::new();
        seed_energy(&mut sim, 100.0);
        assert!(sim.buy_upgrade(UpgradeId::Trampoline));

        let auto_v0 = sim
            .upgrades()
            .into_iter()
            .find(|v| v.id == UpgradeId::AutoPulse)
            .unwrap();
        assert!(auto_v0.is_unlock);
        assert_eq!(auto_v0.effect_label, "Unlock AFK Climb");

        assert!(sim.buy_upgrade(UpgradeId::AutoPulse));
        assert_eq!(sim.auto_pulse_level(), 1);

        let auto_v1 = sim
            .upgrades()
            .into_iter()
            .find(|v| v.id == UpgradeId::AutoPulse)
            .unwrap();
        assert!(!auto_v1.is_unlock);
        assert_eq!(auto_v1.effect_label, "1.6 pulses/sec");

        let mut auto_fire_count = 0usize;
        for _ in 0..600 {
            let out = sim.step(1.0 / 60.0);
            for p in &out.auto_pulses {
                assert!(p.is_auto);
                assert!(p.succeeded);
                auto_fire_count += 1;
            }
        }

        let idle_h = (16.0_f64 * 16.0) / (2.0 * GRAVITY);
        assert!(auto_fire_count >= 4);
        assert!(
            sim.orb().best_altitude > idle_h * 2.5,
            "expected AFK Auto-Thruster climb well above idle baseline {idle_h}, got {}",
            sim.orb().best_altitude
        );
    }

    #[test]
    fn pulse_charge_upgrade_and_upgrade_views() {
        let mut sim = Simulation::new();
        seed_energy(&mut sim, 100.0);

        // Spend 2 charges first so charge == 2.0 out of 4.
        assert!(sim.tap().succeeded);
        assert!(sim.tap().succeeded);
        assert_eq!(sim.orb().charge, 2.0);

        assert!(sim.buy_upgrade(UpgradeId::PulseCharge));
        assert_eq!(sim.orb().max_charge, 5);
        assert_eq!(sim.orb().charge, 3.0);

        // Refill on landing reaches new max_charge of 5.
        for _ in 0..240 {
            sim.step(1.0 / 60.0);
        }
        assert_eq!(sim.orb().charge, 5.0);

        // Buying again at full charge grants +1 immediately (5 -> 6).
        assert!(sim.buy_upgrade(UpgradeId::PulseCharge));
        assert_eq!(sim.orb().max_charge, 6);
        assert_eq!(sim.orb().charge, 6.0);

        // Verify affordable_upgrade_count and high-level Trampoline formatted altitude (>= 1000m).
        seed_energy(&mut sim, 1e30);
        assert_eq!(sim.affordable_upgrade_count(), 5);
        for _ in 0..20 {
            assert!(sim.buy_upgrade(UpgradeId::Trampoline));
        }
        let tramp = sim
            .upgrades()
            .into_iter()
            .find(|v| v.id == UpgradeId::Trampoline)
            .unwrap();
        assert!(
            tramp.effect_label.contains("km • 94% keep"),
            "expected km formatting at high level, got {}",
            tramp.effect_label
        );
    }

    #[test]
    fn save_v3_round_trip_and_v2_or_corrupt_rejection() {
        let mut sim = Simulation::new();
        seed_energy(&mut sim, 50_000.0);
        assert!(sim.buy_upgrade(UpgradeId::Trampoline));
        assert!(sim.buy_upgrade(UpgradeId::Trampoline));
        assert!(sim.buy_upgrade(UpgradeId::TapThrust));
        assert!(sim.buy_upgrade(UpgradeId::PulseCharge));
        assert!(sim.buy_upgrade(UpgradeId::ImpactValue));
        assert!(sim.buy_upgrade(UpgradeId::AutoPulse));

        for _ in 0..300 {
            sim.step(1.0 / 60.0);
        }
        assert!(sim.orb().best_altitude > 10.0);

        let json = sim.to_save_json().expect("serialize v3 save");
        let restored = Simulation::from_save_json(&json).expect("deserialize v3 save");

        assert_eq!(restored.chamber_mode(), ChamberMode::SkyClimb);
        assert!((restored.energy() - sim.energy()).abs() < 1e-9);
        assert!((restored.total_energy() - sim.total_energy()).abs() < 1e-9);
        assert_eq!(restored.total_bounces(), sim.total_bounces());
        assert!((restored.orb().best_altitude - sim.orb().best_altitude).abs() < 1e-9);
        assert_eq!(restored.trampoline_level(), 2);
        assert_eq!(restored.auto_pulse_level(), 1);
        assert_eq!(restored.orb().max_charge, 5);
        assert_eq!(restored.orb().charge, 5.0);
        assert_eq!(restored.upgrades(), sim.upgrades());

        // Rejects v2 save schema cleanly and falls back via load_or_default.
        let v2_save = r#"{
            "version": 2,
            "chamber_mode": "VerticalBounce",
            "energy": 500.0,
            "total_energy": 500.0,
            "total_bounces": 42,
            "trampoline": 2,
            "bounce_value": 1,
            "enclosure": 1,
            "spawn_ball": 3,
            "tap_power": 1
        }"#;
        assert!(Simulation::from_save_json(v2_save).is_err());
        let fallback_v2 = Simulation::load_or_default(v2_save);
        assert_eq!(fallback_v2.energy(), 0.0);
        assert_eq!(fallback_v2.trampoline_level(), 0);
        assert_eq!(fallback_v2.orb().max_charge, BASE_MAX_CHARGE);

        // Rejects corrupt JSON and wrong version.
        assert!(Simulation::from_save_json("{corrupt").is_err());
        let bad_ver = json.replace("\"version\":3", "\"version\":99");
        assert!(Simulation::from_save_json(&bad_ver).is_err());

        let fallback_corrupt = Simulation::load_or_default("not-json");
        assert_eq!(fallback_corrupt.energy(), 0.0);
        assert_eq!(fallback_corrupt.orb().best_altitude, 0.0);

        // Reset returns to clean initial state.
        let mut to_reset = restored;
        to_reset.reset();
        assert_eq!(to_reset.energy(), 0.0);
        assert_eq!(to_reset.total_bounces(), 0);
        assert_eq!(to_reset.trampoline_level(), 0);
        assert_eq!(to_reset.auto_pulse_level(), 0);
        assert_eq!(to_reset.orb().best_altitude, 0.0);
        assert_eq!(to_reset.orb().charge, BASE_MAX_CHARGE as f64);
    }

    #[test]
    fn fall_gravity_scales_with_altitude_for_snappy_high_drops() {
        // Rising uses base gravity; falling increases strictly with altitude.
        assert!((effective_gravity(100.0, 10.0) - GRAVITY).abs() < 1e-9);
        assert!(effective_gravity(10.0, 0.0) > GRAVITY);
        assert!(effective_gravity(100.0, -5.0) > effective_gravity(10.0, -5.0));

        // Dropping from 200m and 2000m both complete well under 2.0s (bounded descent).
        for start_alt in [200.0_f64, 2_000.0_f64] {
            let mut sim = Simulation::new();
            sim.orb.altitude = start_alt;
            sim.orb.current_peak = start_alt;
            sim.orb.velocity_y = 0.0;

            let mut elapsed = 0.0_f64;
            let mut landed = false;
            while elapsed < 2.0 {
                let out = sim.step(1.0 / 60.0);
                elapsed += 1.0 / 60.0;
                if !out.landings.is_empty() {
                    landed = true;
                    break;
                }
            }
            assert!(
                landed,
                "expected drop from {start_alt}m to land within 2.0s (took > {elapsed:.2}s)"
            );
            assert!(
                elapsed < 1.6,
                "expected snappy bounded drop from {start_alt}m, took {elapsed:.2}s"
            );
        }
    }
}
