//! Pure-Rust simulation engine for Cosmic Pulse (zero Godot dependencies).

pub mod economy;
pub mod format;
pub mod physics;
pub mod save;

pub use economy::{
    BASE_MAX_CHARGE, PRESTIGE_MIN_ALTITUDE, PrestigeUpgradeId, PrestigeUpgradeView, SKY_ZONES,
    SkyZone, UpgradeId, UpgradeView, next_sky_zone, sky_zone_for_altitude,
};
pub use format::{format_altitude, format_number, format_rate};
pub use physics::{
    ChamberMode, GRAVITY, GRAVITY_SCALE_EXPONENT, GRAVITY_SCALE_REF_ALTITUDE, LandingEvent,
    OrbState, PeakEvent, PulseEvent, StepOutput, TRAMPOLINE_CONTACT_DURATION, ZoneUnlockEvent,
    arc_gravity_for_peak, launch_speed_for_peak_altitude, peak_altitude_for_launch_speed,
};
pub use save::{SAVE_VERSION, SaveData};

use economy::{PrestigeUpgradeState, RollingEps, UpgradeState};
use physics::{SkyClimbParams, TrampolineContactState, release_trampoline_contact, step_sky_climb};

/// Pure-Rust simulation facade for the Cosmic Pulse unlimited-sky vertical bounce idle game.
#[derive(Debug, Clone)]
pub struct Simulation {
    chamber_mode: ChamberMode,
    energy: f64,
    total_energy: f64,
    run_total_energy: f64,
    total_bounces: u64,
    run_best_altitude: f64,
    starlight_shards: u64,
    prestige_count: u32,
    upgrades: UpgradeState,
    prestige_upgrades: PrestigeUpgradeState,
    orb: OrbState,
    eps: RollingEps,
    arc_gravity: f64,
    trampoline_contact: TrampolineContactState,
    trampoline_flex: f32,
    trampoline_flex_vel: f32,
    peak_emitted_this_arc: bool,
    arc_beat_record: bool,
    peak_meteor_intensity: f32,
    highest_zone_index: usize,
    auto_pulse_cooldown: f64,
}

impl Simulation {
    /// Creates a fresh simulation with the hero orb resting at `0.0m` and full base Charge.
    pub fn new() -> Self {
        Self {
            chamber_mode: ChamberMode::SkyClimb,
            energy: 0.0,
            total_energy: 0.0,
            run_total_energy: 0.0,
            total_bounces: 0,
            run_best_altitude: 0.0,
            starlight_shards: 0,
            prestige_count: 0,
            upgrades: UpgradeState::default(),
            prestige_upgrades: PrestigeUpgradeState::default(),
            orb: OrbState::default(),
            eps: RollingEps::default(),
            arc_gravity: GRAVITY,
            trampoline_contact: TrampolineContactState::default(),
            trampoline_flex: 0.0,
            trampoline_flex_vel: 0.0,
            peak_emitted_this_arc: false,
            arc_beat_record: false,
            peak_meteor_intensity: 0.0,
            highest_zone_index: 0,
            auto_pulse_cooldown: 0.0,
        }
    }

    /// Advances physics, auto-thruster pulses, trampoline spring, rocket burn, and rolling EPS by `dt` seconds.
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
            // Fire Auto-Thruster while actively climbing OR when settled at rest at 0.0m,
            // waiting for any active trampoline elastic contact to finish launching first.
            let in_contact = self.trampoline_contact.is_active();
            let is_climbing =
                !in_contact && (self.orb.velocity_y > 0.0 || self.orb.rocket_burn_remaining > 0.0);
            let resting_at_ground =
                !in_contact && self.orb.altitude <= 0.0 && self.orb.velocity_y <= 0.0;
            if self.auto_pulse_cooldown <= 0.0
                && self.orb.charge >= 1.0
                && (is_climbing || resting_at_ground)
            {
                auto_pulses.push(self.fire_pulse(true));
                self.auto_pulse_cooldown = self
                    .upgrades
                    .auto_pulse_interval(self.prestige_upgrades.hyper_core);
            }
        }

        let warp_mult = self.prestige_upgrades.warp_thrust_mult();
        let params = SkyClimbParams {
            trampoline_level: self.upgrades.trampoline,
            trampoline_retention: self.upgrades.trampoline_retention(),
            trampoline_multiplier: self.upgrades.trampoline_multiplier(),
            impact_base_value: self.upgrades.impact_base_value(),
            booster_rocket_level: self.upgrades.booster_rocket,
            rocket_accel: self.upgrades.rocket_accel(warp_mult),
            rocket_burn_duration: self.upgrades.rocket_burn_duration() as f32,
            prestige_energy_multiplier: self.prestige_upgrades.starlight_yield_mult(),
            meteor_mastery_level: self.prestige_upgrades.meteor_mastery,
        };

        let (landings, peaks, zone_unlocks) = match self.chamber_mode {
            ChamberMode::SkyClimb => step_sky_climb(
                &mut self.orb,
                dt,
                params,
                &mut self.arc_gravity,
                &mut self.trampoline_contact,
                &mut self.peak_emitted_this_arc,
                &mut self.arc_beat_record,
                &mut self.trampoline_flex,
                &mut self.trampoline_flex_vel,
                &mut self.peak_meteor_intensity,
                &mut self.highest_zone_index,
            ),
        };

        self.run_best_altitude = self.run_best_altitude.max(self.orb.current_peak);
        for peak in &peaks {
            self.run_best_altitude = self.run_best_altitude.max(peak.altitude);
        }

        for landing in &landings {
            self.run_best_altitude = self.run_best_altitude.max(landing.peak_altitude);
            self.energy += landing.energy_gained;
            self.total_energy += landing.energy_gained;
            self.run_total_energy += landing.energy_gained;
            self.total_bounces = self.total_bounces.saturating_add(1);
            self.eps.record(landing.energy_gained);
        }

        StepOutput {
            landings,
            peaks,
            auto_pulses,
            zone_unlocks,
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
        // If the player taps during the brief trampoline compression dip, immediately release
        // the trampoline launch so the manual boost stacks cleanly on top of the rebound!
        if self.trampoline_contact.is_active() {
            release_trampoline_contact(
                &mut self.orb,
                &mut self.trampoline_contact,
                &mut self.arc_gravity,
                &mut self.trampoline_flex,
                &mut self.trampoline_flex_vel,
            );
        }

        self.orb.charge = (self.orb.charge - 1.0).max(0.0);
        let warp_mult = self.prestige_upgrades.warp_thrust_mult();
        let thrust = self.upgrades.tap_launch_speed(warp_mult);
        if self.orb.velocity_y <= 0.0 {
            self.orb.velocity_y = thrust;
            self.orb.squash_x = 0.72;
            if self.orb.altitude <= 0.01 {
                let target_peak = peak_altitude_for_launch_speed(thrust);
                self.arc_gravity = arc_gravity_for_peak(target_peak);
            }
        } else {
            self.orb.velocity_y += thrust * 0.68;
            if self.orb.altitude <= 0.01 {
                let target_peak = peak_altitude_for_launch_speed(self.orb.velocity_y);
                self.arc_gravity = self.arc_gravity.max(arc_gravity_for_peak(target_peak));
            }
        }

        if self.upgrades.booster_rocket >= 1
            && self.orb.altitude <= 0.01
            && self.orb.rocket_burn_remaining <= 0.0
        {
            let dur = self.upgrades.rocket_burn_duration() as f32;
            self.orb.rocket_burn_remaining = dur;
            self.orb.rocket_burn_duration = dur;
        }

        let pulse_energy = (self.upgrades.impact_base_value() * 0.25).max(0.25)
            * self.prestige_upgrades.starlight_yield_mult();
        self.energy += pulse_energy;
        self.total_energy += pulse_energy;
        self.run_total_energy += pulse_energy;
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
                if old_level == 0 {
                    // Subtle visual spring settle when the neon trampoline first appears
                    self.trampoline_flex_vel += 12.0;
                }
            }
            UpgradeId::PulseCharge => {
                self.orb.max_charge = self.upgrades.max_charge(self.prestige_upgrades.hyper_core);
                self.orb.charge = (self.orb.charge + 1.0).min(self.orb.max_charge as f64);
            }
            UpgradeId::TapThrust
            | UpgradeId::ImpactValue
            | UpgradeId::AutoPulse
            | UpgradeId::BoosterRocket => {}
        }

        true
    }

    /// Returns whether the current run has reached the minimum altitude (`500m`) for a Horizon Shift.
    pub fn can_prestige(&self) -> bool {
        self.run_best_altitude >= PRESTIGE_MIN_ALTITUDE
    }

    /// Returns the number of Starlight Shards that would be awarded by prestiging right now.
    pub fn pending_prestige_shards(&self) -> u64 {
        if self.run_best_altitude < PRESTIGE_MIN_ALTITUDE {
            0
        } else {
            ((self.run_best_altitude / 250.0).powf(0.65)
                * (1.0 + (self.run_total_energy.max(1.0).log10() / 6.0)))
                .floor()
                .max(1.0) as u64
        }
    }

    /// Performs a Horizon Shift prestige, awarding Starlight Shards and resetting run progress.
    ///
    /// Returns the number of Starlight Shards awarded (`0` if below `PRESTIGE_MIN_ALTITUDE`).
    pub fn prestige(&mut self) -> u64 {
        if !self.can_prestige() {
            return 0;
        }
        let shards = self.pending_prestige_shards();
        self.starlight_shards = self.starlight_shards.saturating_add(shards);
        self.prestige_count = self.prestige_count.saturating_add(1);

        self.energy = 0.0;
        self.run_total_energy = 0.0;
        self.total_bounces = 0;
        self.run_best_altitude = 0.0;
        self.upgrades = UpgradeState::default();
        self.eps = RollingEps::default();
        self.arc_gravity = GRAVITY;
        self.trampoline_contact = TrampolineContactState::default();
        self.trampoline_flex = 0.0;
        self.trampoline_flex_vel = 0.0;
        self.peak_emitted_this_arc = false;
        self.arc_beat_record = false;
        self.peak_meteor_intensity = 0.0;
        self.auto_pulse_cooldown = 0.0;

        let preserved_best = self.orb.best_altitude;
        let max_charge = self.upgrades.max_charge(self.prestige_upgrades.hyper_core);
        self.orb = OrbState {
            max_charge,
            charge: max_charge as f64,
            best_altitude: preserved_best,
            ..OrbState::default()
        };

        if self.prestige_upgrades.meteor_mastery >= 1 {
            self.upgrades.trampoline = 1;
        }

        shards
    }

    /// Returns UI snapshots for all permanent prestige upgrades in canonical order.
    pub fn prestige_upgrades(&self) -> Vec<PrestigeUpgradeView> {
        PrestigeUpgradeId::ALL
            .iter()
            .map(|&id| self.prestige_upgrades.view(id, self.starlight_shards))
            .collect()
    }

    /// Attempts to purchase one level of a permanent prestige upgrade using Starlight Shards.
    pub fn buy_prestige_upgrade(&mut self, id: PrestigeUpgradeId) -> bool {
        if !self.prestige_upgrades.can_afford(id, self.starlight_shards) {
            return false;
        }
        let cost = self.prestige_upgrades.cost_shards(id);
        let old_level = self.prestige_upgrades.level(id);

        self.starlight_shards -= cost;
        self.prestige_upgrades.increment(id);

        match id {
            PrestigeUpgradeId::HyperCore => {
                self.orb.max_charge = self.upgrades.max_charge(self.prestige_upgrades.hyper_core);
                self.orb.charge = (self.orb.charge + 3.0).min(self.orb.max_charge as f64);
            }
            PrestigeUpgradeId::MeteorMastery => {
                if old_level == 0 && self.upgrades.trampoline == 0 {
                    self.upgrades.trampoline = 1;
                    self.trampoline_flex_vel += 12.0;
                }
            }
            PrestigeUpgradeId::WarpThrust | PrestigeUpgradeId::StarlightYield => {}
        }

        true
    }

    /// Number of permanent prestige upgrades currently affordable.
    pub fn affordable_prestige_count(&self) -> u32 {
        PrestigeUpgradeId::ALL
            .iter()
            .filter(|&&id| self.prestige_upgrades.can_afford(id, self.starlight_shards))
            .count() as u32
    }

    /// Returns the current state of the hero orb.
    pub fn orb(&self) -> &OrbState {
        &self.orb
    }

    /// Current spendable energy.
    pub fn energy(&self) -> f64 {
        self.energy
    }

    /// Lifetime energy earned across all runs.
    pub fn total_energy(&self) -> f64 {
        self.total_energy
    }

    /// Landings recorded in the current run.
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

    /// Highest altitude reached in the current run (resets on prestige).
    pub fn run_best_altitude(&self) -> f64 {
        self.run_best_altitude
    }

    /// Highest altitude ever reached across all runs (persists across prestige).
    pub fn lifetime_best_altitude(&self) -> f64 {
        self.orb.best_altitude
    }

    /// Highest Sky Zone currently unlocked.
    pub fn sky_zone(&self) -> SkyZone {
        SKY_ZONES[self.highest_zone_index]
    }

    /// Next Sky Zone above the currently unlocked zone, if any.
    pub fn next_sky_zone(&self) -> Option<SkyZone> {
        next_sky_zone(self.highest_zone_index)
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

    /// Current Booster Rocket upgrade level.
    pub fn booster_rocket_level(&self) -> u32 {
        self.upgrades.booster_rocket
    }

    /// Current spendable Starlight Shards.
    pub fn starlight_shards(&self) -> u64 {
        self.starlight_shards
    }

    /// Number of Horizon Shifts performed.
    pub fn prestige_count(&self) -> u32 {
        self.prestige_count
    }

    /// Number of run upgrades currently affordable and not maxed.
    pub fn affordable_upgrade_count(&self) -> u32 {
        UpgradeId::ALL
            .iter()
            .filter(|&&id| self.upgrades.can_afford(id, self.energy))
            .count() as u32
    }

    /// Returns UI snapshots for all run upgrades in canonical order.
    pub fn upgrades(&self) -> Vec<UpgradeView> {
        UpgradeId::ALL
            .iter()
            .map(|&id| self.upgrades.view(id, self.energy, self.prestige_upgrades))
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
            run_best_altitude: self.run_best_altitude,
            run_total_energy: self.run_total_energy,
            trampoline: self.upgrades.trampoline,
            tap_thrust: self.upgrades.tap_thrust,
            pulse_charge: self.upgrades.pulse_charge,
            impact_value: self.upgrades.impact_value,
            auto_pulse: self.upgrades.auto_pulse,
            booster_rocket: self.upgrades.booster_rocket,
            starlight_shards: self.starlight_shards,
            prestige_count: self.prestige_count,
            warp_thrust: self.prestige_upgrades.warp_thrust,
            starlight_yield: self.prestige_upgrades.starlight_yield,
            hyper_core: self.prestige_upgrades.hyper_core,
            meteor_mastery: self.prestige_upgrades.meteor_mastery,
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
            booster_rocket: data.booster_rocket,
        };
        let prestige_upgrades = PrestigeUpgradeState {
            warp_thrust: data.warp_thrust,
            starlight_yield: data.starlight_yield,
            hyper_core: data.hyper_core,
            meteor_mastery: data.meteor_mastery,
        };

        let max_charge = upgrades.max_charge(prestige_upgrades.hyper_core);
        let highest_zone_index = sky_zone_for_altitude(data.best_altitude).index;

        Ok(Self {
            chamber_mode: data.chamber_mode,
            energy: data.energy,
            total_energy: data.total_energy,
            run_total_energy: data.run_total_energy,
            total_bounces: data.total_bounces,
            run_best_altitude: data.run_best_altitude,
            starlight_shards: data.starlight_shards,
            prestige_count: data.prestige_count,
            upgrades,
            prestige_upgrades,
            orb: OrbState {
                altitude: 0.0,
                velocity_y: 0.0,
                charge: max_charge as f64,
                max_charge,
                current_peak: 0.0,
                best_altitude: data.best_altitude,
                flash: 0.0,
                boost: 0.0,
                trampoline_contact: 0.0,
                squash_x: 1.0,
                rocket_burn_remaining: 0.0,
                rocket_burn_duration: 0.0,
                meteor_intensity: 0.0,
            },
            eps: RollingEps::default(),
            arc_gravity: GRAVITY,
            trampoline_contact: TrampolineContactState::default(),
            trampoline_flex: 0.0,
            trampoline_flex_vel: 0.0,
            peak_emitted_this_arc: false,
            arc_beat_record: false,
            peak_meteor_intensity: 0.0,
            highest_zone_index,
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
        sim.run_total_energy += amount;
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
        assert_eq!(sim.booster_rocket_level(), 0);
        assert_eq!(sim.starlight_shards(), 0);
        assert_eq!(sim.prestige_count(), 0);
        assert_eq!(sim.run_best_altitude(), 0.0);
        assert_eq!(sim.lifetime_best_altitude(), 0.0);
        assert_eq!(sim.sky_zone().index, 0);
        assert_eq!(sim.sky_zone().name, "Neon Grid");
        assert_eq!(sim.next_sky_zone().unwrap().index, 1);
        assert_eq!(sim.affordable_upgrade_count(), 0);
        assert_eq!(sim.affordable_prestige_count(), 0);

        let orb = sim.orb();
        assert_eq!(orb.altitude, 0.0);
        assert_eq!(orb.velocity_y, 0.0);
        assert_eq!(orb.charge, 4.0);
        assert_eq!(orb.max_charge, BASE_MAX_CHARGE);
        assert_eq!(orb.current_peak, 0.0);
        assert_eq!(orb.best_altitude, 0.0);
        assert_eq!(orb.trampoline_contact, 0.0);
        assert_eq!(orb.squash_x, 1.0);
        assert_eq!(orb.rocket_burn_remaining, 0.0);
        assert_eq!(orb.meteor_intensity, 0.0);

        for id in UpgradeId::ALL {
            assert_eq!(UpgradeId::from_key(id.as_key()), Some(id));
        }
        assert_eq!(UpgradeId::from_key("unknown"), None);
        for id in PrestigeUpgradeId::ALL {
            assert_eq!(PrestigeUpgradeId::from_key(id.as_key()), Some(id));
        }
        assert_eq!(PrestigeUpgradeId::from_key("unknown"), None);

        // Stepping 5s without taps produces 0 landings and 0 energy.
        for _ in 0..300 {
            let out = sim.step(1.0 / 60.0);
            assert!(out.landings.is_empty());
            assert!(out.peaks.is_empty());
            assert!(out.auto_pulses.is_empty());
            assert!(out.zone_unlocks.is_empty());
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
        assert!((vy1 - 20.5).abs() < 1e-9);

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
        assert!(peaks[0].altitude > 20.0);

        assert_eq!(landings.len(), 1);
        assert!(!landings[0].used_trampoline);
        assert!((landings[0].peak_altitude - peaks[0].altitude).abs() < 1e-6);
        assert!(landings[0].impact_speed > 35.0);
        assert!(landings[0].meteor_multiplier >= 1.0);

        let expected_factor = (landings[0].peak_altitude / 2.5).max(0.4).powf(1.32);
        let expected_energy = expected_factor * landings[0].meteor_multiplier;
        assert!((landings[0].energy_gained - expected_energy).abs() < 1e-9);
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
    fn elastic_trampoline_instant_repeat_bounce_maintains_percentage() {
        let mut sim = Simulation::new();
        seed_energy(&mut sim, 20.0);

        let tramp_v0 = sim
            .upgrades()
            .into_iter()
            .find(|v| v.id == UpgradeId::Trampoline)
            .unwrap();
        assert!(tramp_v0.is_unlock);
        assert_eq!(tramp_v0.effect_label, "Unlock Repeat Bounce");
        assert!(tramp_v0.can_afford);

        assert!(sim.buy_upgrade(UpgradeId::Trampoline));
        assert_eq!(sim.trampoline_level(), 1);
        // No fake idle levitation when resting on the ground!
        assert_eq!(sim.orb().velocity_y, 0.0);

        let tramp_v1 = sim
            .upgrades()
            .into_iter()
            .find(|v| v.id == UpgradeId::Trampoline)
            .unwrap();
        assert!(!tramp_v1.is_unlock);
        assert_eq!(tramp_v1.effect_label, "72% height kept • 1.35x");

        // Launch with 4 taps and verify instant repeat bounces maintaining ~72% height per bounce.
        for _ in 0..4 {
            assert!(sim.tap().succeeded);
        }

        let mut saw_coupled_contact = false;
        let mut saw_negative_flex = false;
        let mut saw_positive_eps = false;
        let mut rebound_peaks = Vec::new();
        let mut first_impact_speed = 0.0_f64;
        let mut saw_post_contact_launch = false;
        for _ in 0..2400 {
            let out = sim.step(1.0 / 60.0);
            if sim.energy_per_sec() > 0.0 {
                saw_positive_eps = true;
            }
            if !out.landings.is_empty() {
                assert!(out.landings[0].used_trampoline);
                rebound_peaks.push(out.landings[0].peak_altitude);
                if first_impact_speed == 0.0 {
                    first_impact_speed = out.landings[0].impact_speed;
                }
            }
            let contact = sim.orb().trampoline_contact;
            let flex = sim.trampoline_flex();
            if contact > 0.05 {
                saw_coupled_contact = true;
                // Orb bottom must remain 1:1 synced with the trampoline band midpoint during contact!
                assert!(
                    (flex - contact).abs() < 1e-5,
                    "trampoline_flex ({flex}) must equal orb.trampoline_contact ({contact}) during dip"
                );
                assert!(
                    sim.orb().squash_x > 1.0,
                    "expected horizontal squash during trampoline compression"
                );
            }
            if saw_coupled_contact && !saw_post_contact_launch && sim.orb().velocity_y > 0.0 {
                saw_post_contact_launch = true;
                // With symmetric parabolic gravity, 72% height retention gives >= 80% of impact speed!
                assert!(
                    sim.orb().velocity_y >= first_impact_speed * 0.80,
                    "expected snappy elastic rebound speed >= 80% of impact ({:.1} vs {:.1})",
                    sim.orb().velocity_y,
                    first_impact_speed
                );
                assert!(
                    sim.orb().squash_x < 1.0,
                    "expected crisp vertical stretch right off trampoline"
                );
            }
            if flex < -0.001 {
                saw_negative_flex = true;
            }
        }

        assert!(saw_coupled_contact, "expected coupled elastic contact dip");
        assert!(
            saw_post_contact_launch,
            "expected crisp upward launch after coupled dip"
        );
        assert!(rebound_peaks.len() >= 6, "expected chain of repeat bounces");
        // Second bounce peak should be ~72% of first bounce peak.
        let ratio = rebound_peaks[1] / rebound_peaks[0];
        assert!(
            (ratio - 0.72).abs() < 0.02,
            "expected ~72% retained bounce height, got {:.3} ({:.2}m -> {:.2}m)",
            ratio,
            rebound_peaks[0],
            rebound_peaks[1]
        );
        assert!(saw_negative_flex);
        assert!(saw_positive_eps);
        // After decaying below MIN_REBOUND_HEIGHT_M, settles cleanly back at 0.0m.
        assert_eq!(sim.orb().altitude, 0.0);
        assert_eq!(sim.orb().velocity_y, 0.0);

        // Verify tapping mid-contact immediately releases the trampoline rebound and stacks on top.
        let mut sim_tap = Simulation::new();
        seed_energy(&mut sim_tap, 20.0);
        assert!(sim_tap.buy_upgrade(UpgradeId::Trampoline));
        for _ in 0..4 {
            assert!(sim_tap.tap().succeeded);
        }
        let mut tapped_in_contact = false;
        for _ in 0..400 {
            sim_tap.step(1.0 / 60.0);
            if sim_tap.orb().trampoline_contact > 0.05 {
                let p = sim_tap.tap();
                assert!(p.succeeded);
                assert_eq!(sim_tap.orb().trampoline_contact, 0.0);
                assert!(
                    sim_tap.orb().velocity_y > 40.0,
                    "expected tap during contact to stack on top of trampoline rebound"
                );
                tapped_in_contact = true;
                break;
            }
        }
        assert!(
            tapped_in_contact,
            "expected to catch orb during trampoline contact"
        );
    }

    #[test]
    fn booster_rocket_auto_ignites_after_catapult_and_climbs_much_higher() {
        let run_peak_with_rocket = |with_rocket: bool| -> (f64, bool) {
            let mut sim = Simulation::new();
            seed_energy(&mut sim, 10_000.0);
            assert!(sim.buy_upgrade(UpgradeId::Trampoline));
            if with_rocket {
                let rocket_v0 = sim
                    .upgrades()
                    .into_iter()
                    .find(|v| v.id == UpgradeId::BoosterRocket)
                    .unwrap();
                assert!(rocket_v0.is_unlock);
                assert_eq!(rocket_v0.effect_label, "Unlock Rocket Burn");
                assert!(sim.buy_upgrade(UpgradeId::BoosterRocket));
                assert_eq!(sim.booster_rocket_level(), 1);
            }

            // Launch once with 2 taps so the orb bounces off the trampoline.
            assert!(sim.tap().succeeded);
            assert!(sim.tap().succeeded);

            let mut saw_rocket_burn = false;
            let mut post_rebound_peak = 0.0_f64;
            let mut landed_once = false;
            for _ in 0..500 {
                let out = sim.step(1.0 / 60.0);
                if !out.landings.is_empty() {
                    landed_once = true;
                }
                if landed_once {
                    if sim.orb().rocket_burn_remaining > 0.0 {
                        saw_rocket_burn = true;
                    }
                    post_rebound_peak = post_rebound_peak.max(sim.orb().altitude);
                }
            }
            (post_rebound_peak, saw_rocket_burn)
        };

        let (bare_peak, bare_burned) = run_peak_with_rocket(false);
        let (rocket_peak, rocket_burned) = run_peak_with_rocket(true);

        assert!(!bare_burned);
        assert!(
            rocket_burned,
            "expected rocket burn after trampoline rebound"
        );
        assert!(
            rocket_peak > bare_peak * 4.0,
            "expected Booster Rocket to dramatically exceed bare trampoline ({rocket_peak} vs {bare_peak})"
        );
    }

    #[test]
    fn sky_zones_emit_unlock_events_and_apply_multiplier() {
        let mut sim = Simulation::new();
        seed_energy(&mut sim, 10_000.0);
        assert!(sim.buy_upgrade(UpgradeId::Trampoline));
        assert!(sim.buy_upgrade(UpgradeId::BoosterRocket));
        assert!(sim.buy_upgrade(UpgradeId::BoosterRocket));

        // Climb past 50m and 250m via taps + rocket.
        for _ in 0..4 {
            assert!(sim.tap().succeeded);
        }

        let mut unlocks = Vec::new();
        let mut landings = Vec::new();
        for _ in 0..600 {
            let out = sim.step(1.0 / 60.0);
            unlocks.extend(out.zone_unlocks);
            let zone_mult_at_landing = sim.sky_zone().multiplier;
            for l in out.landings {
                landings.push((l, zone_mult_at_landing));
            }
        }

        assert!(
            unlocks
                .iter()
                .any(|u| u.zone_index == 1 && u.zone_name == "Sunset Cloudline"),
            "expected Sunset Cloudline unlock, got {unlocks:?}"
        );
        assert!(
            unlocks
                .iter()
                .any(|u| u.zone_index == 2 && u.zone_name == "Violet Stratosphere"),
            "expected Violet Stratosphere unlock, got {unlocks:?}"
        );
        assert!(sim.sky_zone().index >= 2);
        assert!(sim.sky_zone().multiplier >= 2.5);

        // Verify zone multiplier applies to subsequent landings compared to zone 0 baseline.
        let (last_landing, zone_mult_at_landing) = landings.last().expect("expected landings");
        let peak_factor = (last_landing.peak_altitude / 2.5).max(0.4).powf(1.32);
        let expected =
            1.0 * peak_factor * 1.35 * zone_mult_at_landing * last_landing.meteor_multiplier;
        assert!(
            (last_landing.energy_gained - expected).abs() < 1e-6,
            "expected zone-multiplied payout {expected}, got {}",
            last_landing.energy_gained
        );
    }

    #[test]
    fn meteor_re_entry_slam_builds_intensity_and_multiplies_landing() {
        let mut sim = Simulation::new();
        sim.orb.altitude = 220.0;
        sim.orb.current_peak = 220.0;
        sim.orb.velocity_y = 0.0;

        let mut max_meteor_intensity = 0.0_f32;
        let mut landing = None;
        for _ in 0..200 {
            let out = sim.step(1.0 / 60.0);
            max_meteor_intensity = max_meteor_intensity.max(sim.orb().meteor_intensity);
            if let Some(ev) = out.landings.first() {
                landing = Some(*ev);
                break;
            }
        }

        let ev = landing.expect("orb dropping from 220m should land");
        assert!(
            max_meteor_intensity > 0.5,
            "expected meteor_intensity > 0.5 during 220m drop, got {max_meteor_intensity}"
        );
        assert!(
            ev.meteor_multiplier > 1.5,
            "expected meteor_multiplier > 1.5, got {}",
            ev.meteor_multiplier
        );
    }

    #[test]
    fn horizon_shift_prestige_and_permanent_upgrades() {
        let mut sim = Simulation::new();
        seed_energy(&mut sim, 10_000.0);

        // Below 500m, cannot prestige.
        sim.orb.altitude = 450.0;
        sim.orb.current_peak = 450.0;
        sim.step(1.0 / 60.0);
        assert!(sim.run_best_altitude() < PRESTIGE_MIN_ALTITUDE);
        assert!(!sim.can_prestige());
        assert_eq!(sim.pending_prestige_shards(), 0);
        assert_eq!(sim.prestige(), 0);

        // Above 500m, can prestige and earn shards.
        sim.orb.altitude = 1_200.0;
        sim.orb.current_peak = 1_200.0;
        for _ in 0..180 {
            sim.step(1.0 / 60.0);
        }
        assert!(sim.run_best_altitude() >= 1_200.0);
        assert!(sim.can_prestige());
        let expected_shards = sim.pending_prestige_shards();
        assert!(expected_shards >= 2);

        let lifetime_before = sim.lifetime_best_altitude();
        let awarded = sim.prestige();
        assert_eq!(awarded, expected_shards);
        assert_eq!(sim.starlight_shards(), expected_shards);
        assert_eq!(sim.prestige_count(), 1);
        assert_eq!(sim.energy(), 0.0);
        assert_eq!(sim.total_bounces(), 0);
        assert_eq!(sim.run_best_altitude(), 0.0);
        assert_eq!(sim.trampoline_level(), 0);
        assert_eq!(sim.booster_rocket_level(), 0);
        assert_eq!(sim.lifetime_best_altitude(), lifetime_before);
        assert!(!sim.can_prestige());

        // Give extra shards to test WarpThrust and MeteorMastery.
        sim.starlight_shards = 100;
        assert!(sim.buy_prestige_upgrade(PrestigeUpgradeId::WarpThrust));
        // Tap thrust should now be doubled (2 * 20.5 = 41.0).
        let tap = sim.tap();
        assert!(tap.succeeded);
        assert!(
            (sim.orb().velocity_y - 41.0).abs() < 1e-9,
            "expected doubled tap thrust 41.0, got {}",
            sim.orb().velocity_y
        );

        assert!(sim.buy_prestige_upgrade(PrestigeUpgradeId::MeteorMastery));
        assert_eq!(sim.trampoline_level(), 1);

        // Reach 500m+ again and prestige: MeteorMastery >= 1 starts next run with Trampoline Lv 1.
        sim.run_best_altitude = 600.0;
        sim.orb.best_altitude = sim.orb.best_altitude.max(600.0);
        assert!(sim.prestige() > 0);
        assert_eq!(sim.prestige_count(), 2);
        assert_eq!(sim.trampoline_level(), 1);
        assert_eq!(sim.orb().velocity_y, 0.0);
    }

    #[test]
    fn auto_pulse_unlock_climbs_higher_while_afk() {
        let mut sim = Simulation::new();
        seed_energy(&mut sim, 200.0);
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

        let idle_h = (20.0_f64 * 20.0) / (2.0 * GRAVITY);
        assert!(auto_fire_count >= 4);
        assert!(
            sim.orb().best_altitude > idle_h * 2.0,
            "expected AFK Auto-Thruster climb well above idle baseline {idle_h}, got {}",
            sim.orb().best_altitude
        );
    }

    #[test]
    fn pulse_charge_and_hyper_core_upgrade_views() {
        let mut sim = Simulation::new();
        seed_energy(&mut sim, 100.0);
        sim.starlight_shards = 10;

        assert!(sim.tap().succeeded);
        assert!(sim.tap().succeeded);
        assert_eq!(sim.orb().charge, 2.0);

        assert!(sim.buy_upgrade(UpgradeId::PulseCharge));
        assert_eq!(sim.orb().max_charge, 5);
        assert_eq!(sim.orb().charge, 3.0);

        // HyperCore grants +3 max charge and +3 immediate charge.
        assert!(sim.buy_prestige_upgrade(PrestigeUpgradeId::HyperCore));
        assert_eq!(sim.orb().max_charge, 8);
        assert_eq!(sim.orb().charge, 6.0);

        for _ in 0..240 {
            sim.step(1.0 / 60.0);
        }
        assert_eq!(sim.orb().charge, 8.0);

        seed_energy(&mut sim, 1e30);
        assert_eq!(sim.affordable_upgrade_count(), 6);
        for _ in 0..20 {
            assert!(sim.buy_upgrade(UpgradeId::Trampoline));
        }
        let tramp = sim
            .upgrades()
            .into_iter()
            .find(|v| v.id == UpgradeId::Trampoline)
            .unwrap();
        assert!(
            tramp.effect_label.contains("98% height kept"),
            "expected 98% retention cap at high level, got {}",
            tramp.effect_label
        );
    }

    #[test]
    fn save_v4_round_trip_and_v3_or_corrupt_rejection() {
        let mut sim = Simulation::new();
        seed_energy(&mut sim, 50_000.0);
        assert!(sim.buy_upgrade(UpgradeId::Trampoline));
        assert!(sim.buy_upgrade(UpgradeId::Trampoline));
        assert!(sim.buy_upgrade(UpgradeId::TapThrust));
        assert!(sim.buy_upgrade(UpgradeId::PulseCharge));
        assert!(sim.buy_upgrade(UpgradeId::ImpactValue));
        assert!(sim.buy_upgrade(UpgradeId::AutoPulse));
        assert!(sim.buy_upgrade(UpgradeId::BoosterRocket));

        sim.starlight_shards = 50;
        sim.prestige_count = 3;
        assert!(sim.buy_prestige_upgrade(PrestigeUpgradeId::WarpThrust));
        assert!(sim.buy_prestige_upgrade(PrestigeUpgradeId::StarlightYield));
        assert!(sim.buy_prestige_upgrade(PrestigeUpgradeId::HyperCore));
        assert!(sim.buy_prestige_upgrade(PrestigeUpgradeId::MeteorMastery));

        for _ in 0..1200 {
            sim.step(1.0 / 60.0);
        }
        assert!(sim.orb().best_altitude > 10.0);

        let json = sim.to_save_json().expect("serialize v4 save");
        let restored = Simulation::from_save_json(&json).expect("deserialize v4 save");

        assert_eq!(restored.chamber_mode(), ChamberMode::SkyClimb);
        assert!((restored.energy() - sim.energy()).abs() < 1e-9);
        assert!((restored.total_energy() - sim.total_energy()).abs() < 1e-9);
        assert_eq!(restored.total_bounces(), sim.total_bounces());
        assert!((restored.run_best_altitude() - sim.run_best_altitude()).abs() < 1e-9);
        assert!((restored.lifetime_best_altitude() - sim.lifetime_best_altitude()).abs() < 1e-9);
        assert_eq!(restored.trampoline_level(), 2);
        assert_eq!(restored.auto_pulse_level(), 1);
        assert_eq!(restored.booster_rocket_level(), 1);
        assert_eq!(restored.starlight_shards(), sim.starlight_shards());
        assert_eq!(restored.prestige_count(), 3);
        assert_eq!(restored.orb().max_charge, 8);
        assert_eq!(restored.orb().charge, 8.0);
        assert_eq!(restored.upgrades(), sim.upgrades());
        assert_eq!(restored.prestige_upgrades(), sim.prestige_upgrades());
        assert_eq!(restored.sky_zone(), sim.sky_zone());

        // Rejects v3 save schema cleanly and falls back via load_or_default.
        let v3_save = r#"{
            "version": 3,
            "chamber_mode": "SkyClimb",
            "energy": 500.0,
            "total_energy": 500.0,
            "total_bounces": 42,
            "best_altitude": 120.0,
            "trampoline": 2,
            "tap_thrust": 1,
            "pulse_charge": 1,
            "impact_value": 1,
            "auto_pulse": 1
        }"#;
        assert!(Simulation::from_save_json(v3_save).is_err());
        let fallback_v3 = Simulation::load_or_default(v3_save);
        assert_eq!(fallback_v3.energy(), 0.0);
        assert_eq!(fallback_v3.trampoline_level(), 0);
        assert_eq!(fallback_v3.orb().max_charge, BASE_MAX_CHARGE);

        // Rejects corrupt JSON and wrong version.
        assert!(Simulation::from_save_json("{corrupt").is_err());
        let bad_ver = json.replace("\"version\":4", "\"version\":99");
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
        assert_eq!(to_reset.booster_rocket_level(), 0);
        assert_eq!(to_reset.starlight_shards(), 0);
        assert_eq!(to_reset.prestige_count(), 0);
        assert_eq!(to_reset.orb().best_altitude, 0.0);
        assert_eq!(to_reset.orb().charge, BASE_MAX_CHARGE as f64);
    }

    #[test]
    fn symmetric_parabolic_gravity_scales_air_time_smoothly() {
        // Arc gravity stays symmetric per bounce and increases gently with peak altitude.
        assert_eq!(arc_gravity_for_peak(0.0), GRAVITY);
        assert!(arc_gravity_for_peak(100.0) > GRAVITY);
        assert!(arc_gravity_for_peak(1_000.0) > arc_gravity_for_peak(100.0));

        // Verify exact analytical peak <-> launch speed inverse.
        for target_peak in [4.0_f64, 25.0_f64, 250.0_f64, 5_000.0_f64, 1_000_000.0_f64] {
            let v = launch_speed_for_peak_altitude(target_peak);
            let h = peak_altitude_for_launch_speed(v);
            assert!(
                (h - target_peak).abs() < 1e-6 * target_peak.max(1.0),
                "peak inverse mismatch for {target_peak}: got {h}"
            );
        }

        // Verify clean symmetric parabolic arcs (rise_time ≈ fall_time, impact_speed ≈ launch_speed)
        // and air time genuinely growing with bounce height while staying brisk at km+ altitudes.
        let mut total_times = Vec::new();
        for target_peak in [10.0_f64, 200.0_f64, 2_000.0_f64] {
            let mut sim = Simulation::new();
            let launch_v = launch_speed_for_peak_altitude(target_peak);
            sim.orb.velocity_y = launch_v;
            sim.arc_gravity = arc_gravity_for_peak(target_peak);

            let mut rise_time = 0.0_f64;
            let mut total_time = 0.0_f64;
            let mut peaked = false;
            let mut landing_ev = None;
            while total_time < 15.0 {
                let out = sim.step(1.0 / 60.0);
                total_time += 1.0 / 60.0;
                if !peaked && !out.peaks.is_empty() {
                    peaked = true;
                    rise_time = total_time;
                }
                if let Some(ev) = out.landings.first() {
                    landing_ev = Some(*ev);
                    break;
                }
            }
            assert!(peaked, "expected peak at {target_peak}m");
            let ev = landing_ev.expect("expected landing within 15s");
            assert!(
                (ev.peak_altitude - target_peak).abs() / target_peak < 0.01,
                "expected peak ~{target_peak}m, got {:.2}m",
                ev.peak_altitude
            );
            assert!(
                (ev.impact_speed - launch_v).abs() / launch_v < 0.02,
                "expected symmetric impact speed ~{launch_v:.1}, got {:.1}",
                ev.impact_speed
            );
            let fall_time = total_time - rise_time;
            assert!(
                (fall_time - rise_time).abs() < 0.08,
                "expected symmetric parabolic rise ({rise_time:.2}s) & fall ({fall_time:.2}s)"
            );
            total_times.push(total_time);
        }
        assert!(
            total_times[1] > total_times[0] * 2.0,
            "expected 200m air time ({:.2}s) > 2x 10m ({:.2}s)",
            total_times[1],
            total_times[0]
        );
        assert!(
            total_times[2] > total_times[1] * 1.5,
            "expected 2000m air time ({:.2}s) > 1.5x 200m ({:.2}s)",
            total_times[2],
            total_times[1]
        );
        assert!(
            total_times[2] < 12.0,
            "expected 2000m bounce still brisk (<12.0s), took {:.2}s",
            total_times[2]
        );
    }

    #[test]
    fn auto_pulse_never_stalls_descent_and_always_returns_to_zero() {
        let mut sim = Simulation::new();
        seed_energy(&mut sim, 1e8);
        assert!(sim.buy_upgrade(UpgradeId::Trampoline));
        assert!(sim.buy_upgrade(UpgradeId::AutoPulse));
        for _ in 0..8 {
            assert!(sim.buy_upgrade(UpgradeId::PulseCharge));
        }

        // Climb past apex and verify zero auto-pulses fire while descending, reaching 0.0m swiftly.
        let mut peaked = false;
        let mut descent_time = 0.0_f64;
        let mut landed = false;
        for _ in 0..360 {
            let was_falling = sim.orb().velocity_y < 0.0;
            let out = sim.step(1.0 / 60.0);
            if !out.peaks.is_empty() {
                peaked = true;
            }
            if peaked && was_falling {
                assert!(
                    out.auto_pulses.is_empty(),
                    "auto_pulse must not fire during descent"
                );
                descent_time += 1.0 / 60.0;
            }
            if peaked && !out.landings.is_empty() {
                landed = true;
                assert_eq!(sim.orb().altitude, 0.0);
                break;
            }
        }
        assert!(peaked, "expected orb to reach peak");
        assert!(landed, "expected orb to return cleanly to 0.0m");
        assert!(
            descent_time < 1.6,
            "expected uninterrupted drop to 0.0m, took {descent_time:.2}s"
        );
    }
}
