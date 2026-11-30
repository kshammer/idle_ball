//! Pure-Rust simulation engine for Cosmic Pulse (zero Godot dependencies).

pub mod economy;
pub mod format;
pub mod physics;
pub mod save;

pub use economy::{
    BASE_MAX_CHARGE, BulkMode, MilestoneId, MilestoneUnlockEvent, MilestoneView, OFFLINE_MAX_SECS,
    OFFLINE_MIN_SECS, OfflineReport, PRESTIGE_MIN_ALTITUDE, PrestigeUpgradeId, PrestigeUpgradeView,
    SKY_ZONES, STAGE_TWO_TRIGGER_ALTITUDE, SkyZone, UpgradeId, UpgradeView, next_sky_zone,
    sky_zone_for_altitude,
};
pub use format::{format_altitude, format_number, format_rate};
pub use physics::{
    ChamberMode, GRAVITY, GRAVITY_SCALE_EXPONENT, GRAVITY_SCALE_REF_ALTITUDE, LandingEvent,
    OrbState, PERFECT_RELEASE_GRACE_SEC, PeakEvent, PulseEvent, RingCollectEvent,
    SKY_RING_ALTITUDES, SkyRingView, StepOutput, TRAMPOLINE_CONTACT_DURATION, ZoneUnlockEvent,
    arc_gravity_for_peak, launch_speed_for_peak_altitude, peak_altitude_for_launch_speed,
};
pub use save::{SAVE_VERSION, SaveData};

use std::collections::HashSet;

use economy::{PrestigeUpgradeState, RollingEps, UpgradeState};
use physics::{
    SkyClimbParams, SkyClimbRuntime, TrampolineContactState, release_trampoline_contact,
    step_sky_climb,
};

const AUTO_BUYER_INTERVAL_SEC: f64 = 0.45;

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
    auto_buyer_enabled: bool,
    auto_buyer_cooldown: f64,
    orb: OrbState,
    eps: RollingEps,
    arc_gravity: f64,
    trampoline_contact: TrampolineContactState,
    perfect_grace_remaining: f32,
    bounce_streak: u32,
    best_streak: u32,
    perfect_bounces_total: u64,
    total_rings_collected: u64,
    best_meteor_mult: f64,
    unlocked_milestones: HashSet<MilestoneId>,
    trampoline_flex: f32,
    trampoline_flex_vel: f32,
    peak_emitted_this_arc: bool,
    arc_beat_record: bool,
    stage_two_fired_this_arc: bool,
    collected_rings: [bool; SKY_RING_ALTITUDES.len()],
    peak_meteor_intensity: f32,
    highest_zone_index: usize,
    auto_pulse_cooldown: f64,
    last_saved_unix_secs: u64,
    last_eps_snapshot: f64,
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
            auto_buyer_enabled: false,
            auto_buyer_cooldown: 0.0,
            orb: OrbState::default(),
            eps: RollingEps::default(),
            arc_gravity: GRAVITY,
            trampoline_contact: TrampolineContactState::default(),
            perfect_grace_remaining: 0.0,
            bounce_streak: 0,
            best_streak: 0,
            perfect_bounces_total: 0,
            total_rings_collected: 0,
            best_meteor_mult: 1.0,
            unlocked_milestones: HashSet::new(),
            trampoline_flex: 0.0,
            trampoline_flex_vel: 0.0,
            peak_emitted_this_arc: false,
            arc_beat_record: false,
            stage_two_fired_this_arc: false,
            collected_rings: [false; SKY_RING_ALTITUDES.len()],
            peak_meteor_intensity: 0.0,
            highest_zone_index: 0,
            auto_pulse_cooldown: 0.0,
            last_saved_unix_secs: 0,
            last_eps_snapshot: 0.0,
        }
    }

    /// Advances physics, auto-thruster pulses, orbital drones, sky rings, trampoline spring,
    /// Stage-1/Stage-2 rocket burns, milestones, auto-buyer, and rolling EPS by `dt` seconds.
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

        // Passive Orbital Harvester drones generate continuous Energy scaled by live altitude
        let drone_rate = self.drone_eps();
        if drone_rate > 0.0 {
            let drone_gain = drone_rate * dt as f64;
            self.add_energy(drone_gain);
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
            stage_two_level: self.upgrades.stage_two_booster,
            stage_two_accel: self.upgrades.stage_two_accel(warp_mult),
            stage_two_burn_duration: self.upgrades.stage_two_burn_duration() as f32,
            prestige_energy_multiplier: self.prestige_upgrades.starlight_yield_mult(),
            milestone_energy_multiplier: self.milestone_energy_multiplier(),
            combo_multiplier: self.combo_multiplier(),
            meteor_mastery_level: self.prestige_upgrades.meteor_mastery,
        };

        let phys = match self.chamber_mode {
            ChamberMode::SkyClimb => step_sky_climb(
                &mut self.orb,
                dt,
                params,
                SkyClimbRuntime {
                    arc_gravity: &mut self.arc_gravity,
                    contact: &mut self.trampoline_contact,
                    perfect_grace_remaining: &mut self.perfect_grace_remaining,
                    bounce_streak: &mut self.bounce_streak,
                    best_streak: &mut self.best_streak,
                    peak_emitted_this_arc: &mut self.peak_emitted_this_arc,
                    arc_beat_record: &mut self.arc_beat_record,
                    stage_two_fired_this_arc: &mut self.stage_two_fired_this_arc,
                    collected_rings: &mut self.collected_rings,
                    trampoline_flex: &mut self.trampoline_flex,
                    trampoline_flex_vel: &mut self.trampoline_flex_vel,
                    peak_meteor_intensity: &mut self.peak_meteor_intensity,
                    highest_zone_index: &mut self.highest_zone_index,
                },
            ),
        };

        self.run_best_altitude = self.run_best_altitude.max(self.orb.current_peak);
        for peak in &phys.peaks {
            self.run_best_altitude = self.run_best_altitude.max(peak.altitude);
        }

        for ring in &phys.rings {
            self.total_rings_collected = self.total_rings_collected.saturating_add(1);
            self.add_energy(ring.energy_gained);
        }

        for landing in &phys.landings {
            self.run_best_altitude = self.run_best_altitude.max(landing.peak_altitude);
            self.best_meteor_mult = self.best_meteor_mult.max(landing.meteor_multiplier);
            self.add_energy(landing.energy_gained);
            self.total_bounces = self.total_bounces.saturating_add(1);
        }

        // Prestige Quantum Broker Auto-Buyer: buys cheapest affordable run upgrade every 0.45s
        let mut auto_bought = Vec::new();
        if self.prestige_upgrades.auto_buyer >= 1 && self.auto_buyer_enabled {
            self.auto_buyer_cooldown = (self.auto_buyer_cooldown - dt as f64).max(0.0);
            if self.auto_buyer_cooldown <= 0.0
                && let Some(cheapest) = UpgradeId::ALL
                    .iter()
                    .copied()
                    .filter(|&id| self.upgrades.can_afford(id, self.energy))
                    .min_by(|&a, &b| self.upgrades.cost(a).total_cmp(&self.upgrades.cost(b)))
                && self.buy_upgrade_bulk(cheapest, BulkMode::One) > 0
            {
                auto_bought.push(cheapest);
                self.auto_buyer_cooldown = AUTO_BUYER_INTERVAL_SEC;
            }
        }

        let milestones = self.evaluate_milestones();

        StepOutput {
            landings: phys.landings,
            peaks: phys.peaks,
            auto_pulses,
            zone_unlocks: phys.zone_unlocks,
            rings: phys.rings,
            milestones,
            auto_bought,
            rocket_ignited: phys.rocket_ignited,
            stage_two_ignited: phys.stage_two_ignited,
        }
    }

    fn add_energy(&mut self, amount: f64) {
        if !amount.is_finite() || amount <= 0.0 {
            return;
        }
        self.energy += amount;
        self.total_energy += amount;
        self.run_total_energy += amount;
        self.eps.record(amount);
    }

    /// Returns whether tapping right now will score a Perfect Bounce on the trampoline.
    pub fn trampoline_perfect_window(&self) -> bool {
        self.upgrades.trampoline >= 1
            && (self.trampoline_contact.is_active() || self.perfect_grace_remaining > 0.0)
    }

    /// Spends 1 Charge to boost the orb upward and award immediate pulse energy.
    pub fn tap(&mut self) -> PulseEvent {
        if self.orb.charge < 1.0 {
            return PulseEvent {
                altitude: self.orb.altitude,
                energy_gained: 0.0,
                is_auto: false,
                is_perfect: false,
                charge_remaining: self.orb.charge,
                succeeded: false,
            };
        }
        self.fire_pulse(false)
    }

    fn fire_pulse(&mut self, is_auto: bool) -> PulseEvent {
        let mut is_perfect = false;

        // Manual tap during active trampoline compression or immediate post-launch grace = PERFECT!
        if !is_auto && self.trampoline_contact.is_active() {
            is_perfect = true;
            release_trampoline_contact(
                &mut self.orb,
                &mut self.trampoline_contact,
                &mut self.arc_gravity,
                &mut self.trampoline_flex,
                &mut self.trampoline_flex_vel,
                true,
            );
            self.perfect_grace_remaining = 0.0;
        } else if !is_auto && self.perfect_grace_remaining > 0.0 {
            is_perfect = true;
            self.perfect_grace_remaining = 0.0;
            self.orb.velocity_y *= 1.24;
            self.orb.squash_x = 0.62;
        } else if self.trampoline_contact.is_active() {
            release_trampoline_contact(
                &mut self.orb,
                &mut self.trampoline_contact,
                &mut self.arc_gravity,
                &mut self.trampoline_flex,
                &mut self.trampoline_flex_vel,
                false,
            );
        }

        if is_perfect {
            self.perfect_bounces_total = self.perfect_bounces_total.saturating_add(1);
            self.bounce_streak = self.bounce_streak.saturating_add(1);
            self.best_streak = self.best_streak.max(self.bounce_streak);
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
            self.orb.stage_two_active = false;
        }

        let perfect_mult = if is_perfect { 2.0 } else { 1.0 };
        let pulse_energy = (self.upgrades.impact_base_value() * 0.25).max(0.25)
            * perfect_mult
            * self.combo_multiplier()
            * self.prestige_upgrades.starlight_yield_mult()
            * self.milestone_energy_multiplier();
        self.add_energy(pulse_energy);

        self.orb.flash = if is_perfect { 1.0 } else { 0.85 };
        self.orb.boost = (self.orb.boost + if is_perfect { 0.9 } else { 0.65 }).min(1.5);
        self.peak_emitted_this_arc = false;

        PulseEvent {
            altitude: self.orb.altitude,
            energy_gained: pulse_energy,
            is_auto,
            is_perfect,
            charge_remaining: self.orb.charge,
            succeeded: true,
        }
    }

    /// Attempts to purchase one level of `id`, returning `true` on success.
    pub fn buy_upgrade(&mut self, id: UpgradeId) -> bool {
        self.buy_upgrade_bulk(id, BulkMode::One) > 0
    }

    /// Attempts to purchase multiple levels of `id` according to `mode`, returning levels purchased.
    pub fn buy_upgrade_bulk(&mut self, id: UpgradeId, mode: BulkMode) -> u32 {
        let (count, cost, can_afford) = self.upgrades.bulk_quote(id, self.energy, mode);
        if !can_afford || count == 0 {
            return 0;
        }
        let old_level = self.upgrades.level(id);

        self.energy = (self.energy - cost).max(0.0);
        self.upgrades.add_levels(id, count);

        match id {
            UpgradeId::Trampoline => {
                if old_level == 0 {
                    self.trampoline_flex_vel += 12.0;
                }
            }
            UpgradeId::PulseCharge => {
                self.orb.max_charge = self.upgrades.max_charge(self.prestige_upgrades.hyper_core);
                self.orb.charge = (self.orb.charge + count as f64).min(self.orb.max_charge as f64);
            }
            UpgradeId::TapThrust
            | UpgradeId::ImpactValue
            | UpgradeId::AutoPulse
            | UpgradeId::BoosterRocket
            | UpgradeId::OrbitalDrones
            | UpgradeId::StageTwoBooster => {}
        }

        count
    }

    /// Toggles the prestige Quantum Broker auto-buyer on or off (only effective when owned).
    pub fn set_auto_buyer_enabled(&mut self, enabled: bool) {
        self.auto_buyer_enabled = enabled && self.prestige_upgrades.auto_buyer >= 1;
    }

    pub fn auto_buyer_owned(&self) -> bool {
        self.prestige_upgrades.auto_buyer >= 1
    }

    pub fn auto_buyer_enabled(&self) -> bool {
        self.auto_buyer_owned() && self.auto_buyer_enabled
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
        self.perfect_grace_remaining = 0.0;
        self.bounce_streak = 0;
        self.trampoline_flex = 0.0;
        self.trampoline_flex_vel = 0.0;
        self.peak_emitted_this_arc = false;
        self.arc_beat_record = false;
        self.stage_two_fired_this_arc = false;
        self.collected_rings.fill(false);
        self.peak_meteor_intensity = 0.0;
        self.auto_pulse_cooldown = 0.0;
        self.auto_buyer_cooldown = 0.0;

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

        // Unlock FirstShift milestone immediately on prestige
        self.evaluate_milestones();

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
            PrestigeUpgradeId::AutoBuyer => {
                self.auto_buyer_enabled = true;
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

    /// Evaluates permanent achievement milestones, returning newly unlocked ones.
    fn evaluate_milestones(&mut self) -> Vec<MilestoneUnlockEvent> {
        let mut unlocked_now = Vec::new();
        for id in MilestoneId::ALL {
            if self.unlocked_milestones.contains(&id) {
                continue;
            }
            let met = match id {
                MilestoneId::FirstFlight => self.orb.best_altitude >= 25.0,
                MilestoneId::CloudBreaker => self.orb.best_altitude >= 100.0,
                MilestoneId::HorizonSeeker => self.orb.best_altitude >= 500.0,
                MilestoneId::OrbitalVelocity => self.orb.best_altitude >= 10_000.0,
                MilestoneId::DeepSpace => self.orb.best_altitude >= 1_000_000.0,
                MilestoneId::PerfectRhythm => self.perfect_bounces_total >= 5,
                MilestoneId::StreakMaster => self.best_streak >= 10,
                MilestoneId::RingRunner => self.total_rings_collected >= 25,
                MilestoneId::MeteorBreaker => self.best_meteor_mult >= 2.0,
                MilestoneId::FirstShift => self.prestige_count >= 1,
            };
            if met {
                self.unlocked_milestones.insert(id);
                unlocked_now.push(MilestoneUnlockEvent {
                    id,
                    name: id.name(),
                    bonus_pct: (id.energy_bonus() * 100.0).round() as u32,
                });
            }
        }
        unlocked_now
    }

    /// Permanent cumulative Energy multiplier from unlocked Milestones (`1.00..=3.15`).
    pub fn milestone_energy_multiplier(&self) -> f64 {
        let sum: f64 = self
            .unlocked_milestones
            .iter()
            .map(|id| id.energy_bonus())
            .sum();
        1.0 + sum
    }

    /// Returns UI views for all 10 permanent achievement milestones.
    pub fn milestones(&self) -> Vec<MilestoneView> {
        MilestoneId::ALL
            .iter()
            .map(|&id| {
                let unlocked = self.unlocked_milestones.contains(&id);
                let (curr, target, label) = match id {
                    MilestoneId::FirstFlight => (
                        self.orb.best_altitude,
                        25.0,
                        format!(
                            "{} / 25m",
                            format_altitude(self.orb.best_altitude.min(25.0))
                        ),
                    ),
                    MilestoneId::CloudBreaker => (
                        self.orb.best_altitude,
                        100.0,
                        format!(
                            "{} / 100m",
                            format_altitude(self.orb.best_altitude.min(100.0))
                        ),
                    ),
                    MilestoneId::HorizonSeeker => (
                        self.orb.best_altitude,
                        500.0,
                        format!(
                            "{} / 500m",
                            format_altitude(self.orb.best_altitude.min(500.0))
                        ),
                    ),
                    MilestoneId::OrbitalVelocity => (
                        self.orb.best_altitude,
                        10_000.0,
                        format!(
                            "{} / 10km",
                            format_altitude(self.orb.best_altitude.min(10_000.0))
                        ),
                    ),
                    MilestoneId::DeepSpace => (
                        self.orb.best_altitude,
                        1_000_000.0,
                        format!(
                            "{} / 1Mm",
                            format_altitude(self.orb.best_altitude.min(1_000_000.0))
                        ),
                    ),
                    MilestoneId::PerfectRhythm => (
                        self.perfect_bounces_total as f64,
                        5.0,
                        format!("{} / 5", self.perfect_bounces_total.min(5)),
                    ),
                    MilestoneId::StreakMaster => (
                        self.best_streak as f64,
                        10.0,
                        format!("{} / 10", self.best_streak.min(10)),
                    ),
                    MilestoneId::RingRunner => (
                        self.total_rings_collected as f64,
                        25.0,
                        format!("{} / 25", self.total_rings_collected.min(25)),
                    ),
                    MilestoneId::MeteorBreaker => (
                        self.best_meteor_mult,
                        2.0,
                        format!("{:.1}x / 2.0x", self.best_meteor_mult.min(2.0)),
                    ),
                    MilestoneId::FirstShift => (
                        self.prestige_count as f64,
                        1.0,
                        format!("{} / 1", self.prestige_count.min(1)),
                    ),
                };
                let frac = if unlocked {
                    1.0
                } else {
                    (curr / target).clamp(0.0, 1.0)
                };
                MilestoneView {
                    id,
                    key: id.as_key(),
                    name: id.name(),
                    description: id.description(),
                    bonus_label: format!("+{}% Energy", (id.energy_bonus() * 100.0).round() as u32),
                    progress_label: if unlocked {
                        "UNLOCKED".to_string()
                    } else {
                        label
                    },
                    progress_frac: frac,
                    unlocked,
                }
            })
            .collect()
    }

    pub fn unlocked_milestone_count(&self) -> usize {
        self.unlocked_milestones.len()
    }

    /// Computes and awards offline idle earnings based on elapsed Unix seconds since last save.
    pub fn claim_offline_earnings(&mut self, now_unix_secs: u64) -> OfflineReport {
        if self.last_saved_unix_secs == 0 || now_unix_secs <= self.last_saved_unix_secs {
            self.last_saved_unix_secs = now_unix_secs;
            return OfflineReport::default();
        }

        let has_automation = (self.upgrades.trampoline >= 1 && self.upgrades.auto_pulse >= 1)
            || self.upgrades.orbital_drones >= 1;
        let raw_elapsed = now_unix_secs.saturating_sub(self.last_saved_unix_secs);
        self.last_saved_unix_secs = now_unix_secs;

        if !has_automation || raw_elapsed < OFFLINE_MIN_SECS {
            return OfflineReport::default();
        }

        let capped_secs = raw_elapsed.min(OFFLINE_MAX_SECS);
        let zone_mult = sky_zone_for_altitude(self.orb.best_altitude).multiplier;
        let base_drone_eps = self
            .upgrades
            .drone_base_eps(self.run_best_altitude.max(10.0) * 0.45)
            * zone_mult
            * self.prestige_upgrades.starlight_yield_mult()
            * self.milestone_energy_multiplier();
        let auto_baseline_eps = if self.upgrades.trampoline >= 1 && self.upgrades.auto_pulse >= 1 {
            let ref_peak = self.run_best_altitude.max(12.0);
            let peak_factor = (ref_peak / 2.5).max(0.4).powf(1.32);
            (self.upgrades.impact_base_value()
                * peak_factor
                * self.upgrades.trampoline_multiplier()
                * zone_mult
                * self.prestige_upgrades.starlight_yield_mult()
                * self.milestone_energy_multiplier())
                / 6.0
        } else {
            0.0
        };

        let offline_rate = (self.last_eps_snapshot * 0.60).max(base_drone_eps + auto_baseline_eps);
        let gained = offline_rate * (capped_secs as f64);
        if !gained.is_finite() || gained <= 0.0 {
            return OfflineReport::default();
        }

        self.energy += gained;
        self.total_energy += gained;
        self.run_total_energy += gained;
        self.last_eps_snapshot = offline_rate;

        OfflineReport {
            elapsed_secs: capped_secs,
            energy_gained: gained,
        }
    }

    /// Active Bounce Streak count (resets when resting at 0m).
    pub fn bounce_streak(&self) -> u32 {
        self.bounce_streak
    }

    /// Smooth momentum combo multiplier from active Bounce Streak (`1.0x..=6.0x`).
    pub fn combo_multiplier(&self) -> f64 {
        let first_tier = self.bounce_streak.min(25) as f64 * 0.12;
        let second_tier = self.bounce_streak.saturating_sub(25).min(50) as f64 * 0.04;
        1.0 + first_tier + second_tier
    }

    /// Current passive Energy/sec produced by Orbital Harvesters.
    pub fn drone_eps(&self) -> f64 {
        let base = self.upgrades.drone_base_eps(self.orb.altitude);
        if base <= 0.0 {
            return 0.0;
        }
        let zone_mult = sky_zone_for_altitude(self.orb.best_altitude).multiplier;
        base * zone_mult
            * self.combo_multiplier()
            * self.prestige_upgrades.starlight_yield_mult()
            * self.milestone_energy_multiplier()
    }

    /// Returns all floating Sky Rings and whether each has been collected on the current arc.
    pub fn sky_rings(&self) -> Vec<SkyRingView> {
        SKY_RING_ALTITUDES
            .iter()
            .enumerate()
            .map(|(index, &altitude)| SkyRingView {
                index,
                altitude,
                collected: self.collected_rings[index],
            })
            .collect()
    }

    /// Returns the current state of the hero orb.
    pub fn orb(&self) -> &OrbState {
        &self.orb
    }

    pub fn energy(&self) -> f64 {
        self.energy
    }

    pub fn total_energy(&self) -> f64 {
        self.total_energy
    }

    pub fn total_bounces(&self) -> u64 {
        self.total_bounces
    }

    pub fn energy_per_sec(&self) -> f64 {
        self.eps.rate()
    }

    pub fn chamber_mode(&self) -> ChamberMode {
        self.chamber_mode
    }

    pub fn run_best_altitude(&self) -> f64 {
        self.run_best_altitude
    }

    pub fn lifetime_best_altitude(&self) -> f64 {
        self.orb.best_altitude
    }

    pub fn sky_zone(&self) -> SkyZone {
        SKY_ZONES[self.highest_zone_index]
    }

    pub fn next_sky_zone(&self) -> Option<SkyZone> {
        next_sky_zone(self.highest_zone_index)
    }

    pub fn trampoline_level(&self) -> u32 {
        self.upgrades.trampoline
    }

    pub fn trampoline_flex(&self) -> f32 {
        self.trampoline_flex
    }

    pub fn auto_pulse_level(&self) -> u32 {
        self.upgrades.auto_pulse
    }

    pub fn booster_rocket_level(&self) -> u32 {
        self.upgrades.booster_rocket
    }

    pub fn orbital_drones_level(&self) -> u32 {
        self.upgrades.orbital_drones
    }

    pub fn stage_two_level(&self) -> u32 {
        self.upgrades.stage_two_booster
    }

    pub fn starlight_shards(&self) -> u64 {
        self.starlight_shards
    }

    pub fn prestige_count(&self) -> u32 {
        self.prestige_count
    }

    pub fn perfect_bounces_total(&self) -> u64 {
        self.perfect_bounces_total
    }

    pub fn total_rings_collected(&self) -> u64 {
        self.total_rings_collected
    }

    pub fn affordable_upgrade_count(&self) -> u32 {
        UpgradeId::ALL
            .iter()
            .filter(|&&id| self.upgrades.can_afford(id, self.energy))
            .count() as u32
    }

    /// Returns UI snapshots for all run upgrades in canonical order (`x1` mode).
    pub fn upgrades(&self) -> Vec<UpgradeView> {
        self.upgrades_for_bulk(BulkMode::One)
    }

    /// Returns UI snapshots for all run upgrades quoted for `mode` (`x1`, `x10`, `MAX`).
    pub fn upgrades_for_bulk(&self, mode: BulkMode) -> Vec<UpgradeView> {
        UpgradeId::ALL
            .iter()
            .map(|&id| {
                self.upgrades
                    .view(id, self.energy, self.prestige_upgrades, mode)
            })
            .collect()
    }

    /// Serializes persistent state into versioned JSON (`last_saved_unix_secs = 0`).
    pub fn to_save_json(&self) -> Result<String, String> {
        self.to_save_json_at(self.last_saved_unix_secs)
    }

    /// Serializes persistent state into versioned JSON stamped with `now_unix_secs`.
    pub fn to_save_json_at(&self, now_unix_secs: u64) -> Result<String, String> {
        let mut unlocked: Vec<String> = self
            .unlocked_milestones
            .iter()
            .map(|m| m.as_key().to_string())
            .collect();
        unlocked.sort();

        let eps_snap = self.energy_per_sec().max(self.drone_eps());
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
            stage_two_booster: self.upgrades.stage_two_booster,
            orbital_drones: self.upgrades.orbital_drones,
            starlight_shards: self.starlight_shards,
            prestige_count: self.prestige_count,
            warp_thrust: self.prestige_upgrades.warp_thrust,
            starlight_yield: self.prestige_upgrades.starlight_yield,
            hyper_core: self.prestige_upgrades.hyper_core,
            meteor_mastery: self.prestige_upgrades.meteor_mastery,
            auto_buyer: self.prestige_upgrades.auto_buyer,
            auto_buyer_enabled: self.auto_buyer_enabled(),
            perfect_bounces_total: self.perfect_bounces_total,
            total_rings_collected: self.total_rings_collected,
            best_streak: self.best_streak,
            best_meteor_mult: self.best_meteor_mult,
            unlocked_milestones: unlocked,
            last_saved_unix_secs: now_unix_secs,
            last_eps_snapshot: eps_snap,
        };
        payload.to_json()
    }

    /// Restores a simulation from versioned JSON (v4 or v5), returning an error on invalid input.
    pub fn from_save_json(json: &str) -> Result<Self, String> {
        let data = SaveData::from_json(json)?;
        let upgrades = UpgradeState {
            trampoline: data.trampoline,
            tap_thrust: data.tap_thrust,
            pulse_charge: data.pulse_charge,
            impact_value: data.impact_value,
            auto_pulse: data.auto_pulse,
            booster_rocket: data.booster_rocket,
            orbital_drones: data.orbital_drones,
            stage_two_booster: data.stage_two_booster,
        };
        let prestige_upgrades = PrestigeUpgradeState {
            warp_thrust: data.warp_thrust,
            starlight_yield: data.starlight_yield,
            hyper_core: data.hyper_core,
            meteor_mastery: data.meteor_mastery,
            auto_buyer: data.auto_buyer,
        };

        let max_charge = upgrades.max_charge(prestige_upgrades.hyper_core);
        let highest_zone_index = sky_zone_for_altitude(data.best_altitude).index;
        let unlocked_milestones: HashSet<MilestoneId> = data
            .unlocked_milestones
            .iter()
            .filter_map(|k| MilestoneId::from_key(k))
            .collect();

        let mut sim = Self {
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
            auto_buyer_enabled: data.auto_buyer_enabled && prestige_upgrades.auto_buyer >= 1,
            auto_buyer_cooldown: 0.0,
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
                stage_two_active: false,
                meteor_intensity: 0.0,
            },
            eps: RollingEps::default(),
            arc_gravity: GRAVITY,
            trampoline_contact: TrampolineContactState::default(),
            perfect_grace_remaining: 0.0,
            bounce_streak: 0,
            best_streak: data.best_streak,
            perfect_bounces_total: data.perfect_bounces_total,
            total_rings_collected: data.total_rings_collected,
            best_meteor_mult: data.best_meteor_mult,
            unlocked_milestones,
            trampoline_flex: 0.0,
            trampoline_flex_vel: 0.0,
            peak_emitted_this_arc: false,
            arc_beat_record: false,
            stage_two_fired_this_arc: false,
            collected_rings: [false; SKY_RING_ALTITUDES.len()],
            peak_meteor_intensity: 0.0,
            highest_zone_index,
            auto_pulse_cooldown: 0.0,
            last_saved_unix_secs: data.last_saved_unix_secs,
            last_eps_snapshot: data.last_eps_snapshot,
        };
        sim.evaluate_milestones();
        Ok(sim)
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
        assert_eq!(sim.total_bounces(), 0);
        assert_eq!(sim.trampoline_level(), 0);
        assert_eq!(sim.orbital_drones_level(), 0);
        assert_eq!(sim.stage_two_level(), 0);
        assert_eq!(sim.bounce_streak(), 0);
        assert_eq!(sim.combo_multiplier(), 1.0);
        assert_eq!(sim.milestone_energy_multiplier(), 1.0);
        assert_eq!(sim.milestones().len(), 10);
        assert_eq!(sim.upgrades().len(), 8);
        assert_eq!(sim.prestige_upgrades().len(), 5);
        assert_eq!(sim.sky_rings().len(), SKY_RING_ALTITUDES.len());

        for id in UpgradeId::ALL {
            assert_eq!(UpgradeId::from_key(id.as_key()), Some(id));
        }
        for id in PrestigeUpgradeId::ALL {
            assert_eq!(PrestigeUpgradeId::from_key(id.as_key()), Some(id));
        }
        for id in MilestoneId::ALL {
            assert_eq!(MilestoneId::from_key(id.as_key()), Some(id));
        }

        for _ in 0..180 {
            let out = sim.step(1.0 / 60.0);
            assert!(out.landings.is_empty());
            assert!(out.rings.is_empty());
        }
        assert_eq!(sim.energy(), 0.0);
        assert_eq!(sim.orb().altitude, 0.0);
    }

    #[test]
    fn per_bounce_charge_limit_and_fifth_tap_rejected() {
        let mut sim = Simulation::new();
        for i in 0..4 {
            let p = sim.tap();
            assert!(p.succeeded);
            assert!(!p.is_perfect);
            assert_eq!(p.charge_remaining, (3 - i) as f64);
        }
        let p5 = sim.tap();
        assert!(!p5.succeeded);
    }

    #[test]
    fn sky_rings_refill_charge_award_energy_and_unlock_milestones() {
        let mut sim = Simulation::new();
        for _ in 0..4 {
            assert!(sim.tap().succeeded);
        }
        assert_eq!(sim.orb().charge, 0.0);

        let mut collected_rings = Vec::new();
        let mut unlocked_milestones = Vec::new();
        for _ in 0..400 {
            let out = sim.step(1.0 / 60.0);
            collected_rings.extend(out.rings);
            unlocked_milestones.extend(out.milestones);
        }

        // 4 taps climb to ~45m, crossing the 25m Sky Ring cleanly!
        assert!(
            !collected_rings.is_empty(),
            "expected to cross 25m Sky Ring during 4-tap climb"
        );
        assert_eq!(collected_rings[0].altitude, 25.0);
        assert!(collected_rings[0].charge_refilled);
        assert!(collected_rings[0].energy_gained > 0.0);
        assert_eq!(sim.total_rings_collected(), 1);
        assert!(
            unlocked_milestones
                .iter()
                .any(|m| m.id == MilestoneId::FirstFlight),
            "expected FirstFlight milestone unlocked at 25m"
        );
        assert!(sim.milestone_energy_multiplier() >= 1.10);
    }

    #[test]
    fn elastic_trampoline_coupled_contact_streak_and_perfect_bounce() {
        let mut sim = Simulation::new();
        seed_energy(&mut sim, 20.0);
        assert!(sim.buy_upgrade(UpgradeId::Trampoline));

        for _ in 0..4 {
            assert!(sim.tap().succeeded);
        }

        let mut saw_coupled_contact = false;
        let mut saw_post_contact_launch = false;
        let mut first_impact_speed = 0.0_f64;
        let mut rebound_peaks = Vec::new();
        for _ in 0..2400 {
            let out = sim.step(1.0 / 60.0);
            if !out.landings.is_empty() {
                rebound_peaks.push(out.landings[0].peak_altitude);
                if first_impact_speed == 0.0 {
                    first_impact_speed = out.landings[0].impact_speed;
                }
            }
            let contact = sim.orb().trampoline_contact;
            let flex = sim.trampoline_flex();
            if contact > 0.05 {
                saw_coupled_contact = true;
                assert!((flex - contact).abs() < 1e-5);
                assert!(sim.trampoline_perfect_window());
            }
            if saw_coupled_contact && !saw_post_contact_launch && sim.orb().velocity_y > 0.0 {
                saw_post_contact_launch = true;
                assert!(sim.orb().velocity_y >= first_impact_speed * 0.80);
                assert!(sim.bounce_streak() >= 1);
                assert!(sim.combo_multiplier() > 1.0);
            }
        }
        assert!(saw_coupled_contact && saw_post_contact_launch);
        let ratio = rebound_peaks[1] / rebound_peaks[0];
        assert!((ratio - 0.72).abs() < 0.02);

        // Verify Perfect Bounce timing right during trampoline contact!
        let mut sim_perf = Simulation::new();
        seed_energy(&mut sim_perf, 20.0);
        assert!(sim_perf.buy_upgrade(UpgradeId::Trampoline));
        for _ in 0..4 {
            assert!(sim_perf.tap().succeeded);
        }
        let mut scored_perfect = false;
        for _ in 0..400 {
            sim_perf.step(1.0 / 60.0);
            if sim_perf.orb().trampoline_contact > 0.05 {
                let p = sim_perf.tap();
                assert!(p.succeeded);
                assert!(
                    p.is_perfect,
                    "expected tap during contact to score Perfect Bounce"
                );
                assert_eq!(sim_perf.perfect_bounces_total(), 1);
                assert!(sim_perf.bounce_streak() >= 2);
                scored_perfect = true;
                break;
            }
        }
        assert!(scored_perfect);
    }

    #[test]
    fn stage_two_booster_and_orbital_drones_scale_high() {
        let mut sim = Simulation::new();
        seed_energy(&mut sim, 100_000.0);
        assert!(sim.buy_upgrade(UpgradeId::Trampoline));
        assert!(sim.buy_upgrade(UpgradeId::BoosterRocket));
        assert!(sim.buy_upgrade(UpgradeId::OrbitalDrones));
        assert!(sim.buy_upgrade(UpgradeId::StageTwoBooster));

        assert!(sim.drone_eps() > 0.0);
        let before_e = sim.energy();
        sim.step(1.0 / 60.0);
        assert!(
            sim.energy() > before_e,
            "expected Orbital Drones passive Energy"
        );

        for _ in 0..4 {
            assert!(sim.tap().succeeded);
        }
        let mut saw_stage_two = false;
        for _ in 0..600 {
            let out = sim.step(1.0 / 60.0);
            if out.stage_two_ignited || sim.orb().stage_two_active {
                saw_stage_two = true;
                break;
            }
        }
        assert!(saw_stage_two, "expected Stage-2 Ignition past 120m");
    }

    #[test]
    fn bulk_buy_auto_buyer_offline_earnings_and_save_v5_migration() {
        let mut sim = Simulation::new();
        seed_energy(&mut sim, 50_000.0);

        // Bulk buy x10 on TapThrust
        let bought_10 = sim.buy_upgrade_bulk(UpgradeId::TapThrust, BulkMode::Ten);
        assert_eq!(bought_10, 10);

        // Bulk buy MAX on ImpactValue
        let bought_max = sim.buy_upgrade_bulk(UpgradeId::ImpactValue, BulkMode::Max);
        assert!(bought_max >= 5);

        // Prestige Auto-Buyer automatically buys cheapest affordable run upgrade
        sim.starlight_shards = 20;
        assert!(sim.buy_prestige_upgrade(PrestigeUpgradeId::AutoBuyer));
        assert!(sim.auto_buyer_owned() && sim.auto_buyer_enabled());
        seed_energy(&mut sim, 1_000.0);
        let mut saw_auto_buy = false;
        for _ in 0..60 {
            let out = sim.step(1.0 / 60.0);
            if !out.auto_bought.is_empty() {
                saw_auto_buy = true;
                break;
            }
        }
        assert!(
            saw_auto_buy,
            "expected Quantum Broker Auto-Buyer to purchase upgrade"
        );

        // Offline earnings round-trip via Save v5
        assert!(sim.buy_upgrade(UpgradeId::OrbitalDrones));
        let json = sim.to_save_json_at(1_700_000_000).expect("save v5");
        let mut restored = Simulation::from_save_json(&json).expect("load v5");
        let report = restored.claim_offline_earnings(1_700_003_600);
        assert_eq!(report.elapsed_secs, 3600);
        assert!(report.energy_gained > 100.0);
        assert!(restored.energy() > sim.energy());

        // Seamless v4 -> v5 migration still succeeds, while v3 is rejected
        let v4_save = r#"{
            "version": 4,
            "chamber_mode": "SkyClimb",
            "energy": 500.0,
            "total_energy": 900.0,
            "total_bounces": 12,
            "best_altitude": 140.0,
            "run_best_altitude": 140.0,
            "run_total_energy": 900.0,
            "trampoline": 2,
            "tap_thrust": 1,
            "pulse_charge": 1,
            "impact_value": 1,
            "auto_pulse": 1,
            "booster_rocket": 1,
            "starlight_shards": 4,
            "prestige_count": 1,
            "warp_thrust": 1,
            "starlight_yield": 0,
            "hyper_core": 0,
            "meteor_mastery": 0
        }"#;
        let migrated = Simulation::from_save_json(v4_save).expect("v4 migration should succeed");
        assert_eq!(migrated.energy(), 500.0);
        assert_eq!(migrated.trampoline_level(), 2);
        assert!(migrated.unlocked_milestone_count() >= 3); // 140m + 1 prestige -> FirstFlight, CloudBreaker, FirstShift!

        let v3_save = v4_save.replace("\"version\": 4", "\"version\": 3");
        assert!(Simulation::from_save_json(&v3_save).is_err());
    }

    #[test]
    fn symmetric_parabolic_gravity_scales_air_time_smoothly() {
        for target_peak in [4.0_f64, 25.0_f64, 250.0_f64, 5_000.0_f64, 1_000_000.0_f64] {
            let v = launch_speed_for_peak_altitude(target_peak);
            let h = peak_altitude_for_launch_speed(v);
            assert!((h - target_peak).abs() < 1e-6 * target_peak.max(1.0));
        }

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
            assert!(peaked);
            let ev = landing_ev.expect("expected landing");
            assert!((ev.peak_altitude - target_peak).abs() / target_peak < 0.01);
            assert!((ev.impact_speed - launch_v).abs() / launch_v < 0.02);
            let fall_time = total_time - rise_time;
            assert!((fall_time - rise_time).abs() < 0.08);
            total_times.push(total_time);
        }
        assert!(total_times[1] > total_times[0] * 2.0);
        assert!(total_times[2] > total_times[1] * 1.5);
        assert!(total_times[2] < 12.0);
    }
}
