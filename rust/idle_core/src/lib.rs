//! Pure-Rust simulation engine for Cosmic Pulse (zero Godot dependencies).

pub mod economy;
pub mod endgame;
pub mod format;
pub mod physics;
pub mod research;
pub mod save;

pub use economy::{
    BASE_MAX_CHARGE, BulkMode, FlightCore, MilestoneId, MilestoneUnlockEvent, MilestoneView,
    OFFLINE_MAX_SECS, OFFLINE_MIN_SECS, OfflineReport, PRESTIGE_MIN_ALTITUDE, PrestigeUpgradeId,
    PrestigeUpgradeView, SKY_ZONES, STAGE_THREE_TRIGGER_ALTITUDE, STAGE_TWO_TRIGGER_ALTITUDE,
    SkyZone, UpgradeId, UpgradeView, next_sky_zone, sky_zone_for_altitude,
};
pub use endgame::{
    ASTRAL_BEACON_FINAL_ALTITUDE, ASTRAL_BEACON_MAX_STAGE, COSMIC_FOLD_MIN_ALTITUDE,
    ChallengeCompleteEvent, ChallengeId, ChallengeView, VoidRelicId, VoidRelicView,
    astral_beacon_stage_cost, astral_beacon_stage_name,
};
pub use format::{format_altitude, format_number, format_rate};
pub use physics::{
    ChamberMode, GRAVITY, GRAVITY_SCALE_EXPONENT, GRAVITY_SCALE_REF_ALTITUDE, LandingEvent,
    OrbState, PERFECT_RELEASE_GRACE_SEC, PeakEvent, PulseEvent, RingCollectEvent,
    SKY_RING_ALTITUDES, SkyRingView, StepOutput, TRAMPOLINE_CONTACT_DURATION, ZoneUnlockEvent,
    arc_gravity_for_peak, is_prism_ring_index, launch_speed_for_peak_altitude,
    peak_altitude_for_launch_speed,
};
pub use research::{
    ActiveResearch, COSMIC_EVENT_WINDOW_SECS, CosmicEventId, MAX_OVERDRIVE_SECS,
    OVERDRIVE_ENERGY_MULT, ResearchCompleteEvent, ResearchId, ResearchView, format_duration_secs,
};
pub use save::{SAVE_VERSION, SaveData};

use std::collections::HashSet;

use economy::{PrestigeUpgradeState, RollingEps, UpgradeState};
use endgame::VoidRelicState;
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
    active_core: FlightCore,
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
    completed_research: HashSet<ResearchId>,
    active_research: Vec<ActiveResearch>,
    void_prisms: u64,
    cosmic_fold_count: u32,
    void_relics: VoidRelicState,
    active_challenge: Option<ChallengeId>,
    completed_challenges: HashSet<ChallengeId>,
    astral_beacon_stage: u32,
    current_cosmic_event: CosmicEventId,
    cosmic_event_remaining_secs: u64,
    overdrive_remaining_secs: f64,
    last_offline_energy_gained: f64,
    total_playtime_secs: f64,
    trampoline_flex: f32,
    trampoline_flex_vel: f32,
    peak_emitted_this_arc: bool,
    arc_beat_record: bool,
    stage_two_fired_this_arc: bool,
    stage_three_fired_this_arc: bool,
    collected_rings: [bool; SKY_RING_ALTITUDES.len()],
    rings_collected_this_arc: u32,
    peak_meteor_intensity: f32,
    highest_zone_index: usize,
    auto_pulse_cooldown: f64,
    last_saved_unix_secs: u64,
    last_eps_snapshot: f64,
}

impl Simulation {
    /// Creates a fresh simulation with the hero orb resting at `0.0m` and Pulse Core active.
    pub fn new() -> Self {
        let upgrades = UpgradeState::default();
        let prestige_upgrades = PrestigeUpgradeState::default();
        let active_core = FlightCore::default();
        let max_charge = upgrades.max_charge(prestige_upgrades.hyper_core, active_core);
        Self {
            chamber_mode: ChamberMode::SkyClimb,
            energy: 0.0,
            total_energy: 0.0,
            run_total_energy: 0.0,
            total_bounces: 0,
            run_best_altitude: 0.0,
            starlight_shards: 0,
            prestige_count: 0,
            upgrades,
            prestige_upgrades,
            active_core,
            auto_buyer_enabled: false,
            auto_buyer_cooldown: 0.0,
            orb: OrbState {
                max_charge,
                charge: max_charge as f64,
                ..OrbState::default()
            },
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
            completed_research: HashSet::new(),
            active_research: Vec::new(),
            void_prisms: 0,
            cosmic_fold_count: 0,
            void_relics: VoidRelicState::default(),
            active_challenge: None,
            completed_challenges: HashSet::new(),
            astral_beacon_stage: 0,
            current_cosmic_event: CosmicEventId::SolarWind,
            cosmic_event_remaining_secs: COSMIC_EVENT_WINDOW_SECS,
            overdrive_remaining_secs: 0.0,
            last_offline_energy_gained: 0.0,
            total_playtime_secs: 0.0,
            trampoline_flex: 0.0,
            trampoline_flex_vel: 0.0,
            peak_emitted_this_arc: false,
            arc_beat_record: false,
            stage_two_fired_this_arc: false,
            stage_three_fired_this_arc: false,
            collected_rings: [false; SKY_RING_ALTITUDES.len()],
            rings_collected_this_arc: 0,
            peak_meteor_intensity: 0.0,
            highest_zone_index: 0,
            auto_pulse_cooldown: 0.0,
            last_saved_unix_secs: 0,
            last_eps_snapshot: 0.0,
        }
    }

    /// Advances physics, auto-thruster pulses, orbital drones, sky rings, trampoline spring,
    /// Stage-1/2/3 burns, Capacitor slingshots, milestones, auto-buyer, and rolling EPS.
    pub fn step(&mut self, dt: f32) -> StepOutput {
        if !dt.is_finite() || dt <= 0.0 {
            return StepOutput::default();
        }
        let dt = dt.clamp(0.0, 0.1);
        self.eps.advance(dt);
        self.total_playtime_secs += dt as f64;
        if self.overdrive_remaining_secs > 0.0 {
            self.overdrive_remaining_secs = (self.overdrive_remaining_secs - dt as f64).max(0.0);
        }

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

        let drone_rate = self.drone_eps();
        if drone_rate > 0.0 {
            self.add_energy(drone_rate * dt as f64);
        }

        let warp_mult = self.prestige_upgrades.warp_thrust_mult()
            * self.research_thrust_mult()
            * self.current_cosmic_event.thrust_mult();
        let warp_stage_mult = if self.has_research(ResearchId::WarpCooling) {
            1.40
        } else {
            1.0
        };
        let cap_research_mult = if self.has_research(ResearchId::CapacitorTuning) {
            1.35
        } else {
            1.0
        };
        let rockets_allowed = self.active_challenge != Some(ChallengeId::PureElastic);
        let trampoline_allowed = self.active_challenge != Some(ChallengeId::FreefallSprint);
        let gravity_mult = self
            .active_challenge
            .map_or(1.0, ChallengeId::gravity_multiplier);
        let params = SkyClimbParams {
            trampoline_level: if trampoline_allowed {
                self.upgrades.trampoline
            } else {
                0
            },
            trampoline_retention: self.upgrades.trampoline_retention(),
            trampoline_multiplier: self.upgrades.trampoline_multiplier(),
            impact_base_value: self.upgrades.impact_base_value(),
            booster_rocket_level: if rockets_allowed {
                self.upgrades.booster_rocket
            } else {
                0
            },
            rocket_accel: self.upgrades.rocket_accel(warp_mult, self.active_core),
            rocket_burn_duration: self.upgrades.rocket_burn_duration() as f32,
            stage_two_level: if rockets_allowed {
                self.upgrades.stage_two_booster
            } else {
                0
            },
            stage_two_accel: self
                .upgrades
                .stage_two_accel(warp_mult * warp_stage_mult, self.active_core),
            stage_two_burn_duration: self.upgrades.stage_two_burn_duration() as f32,
            kinetic_capacitor_boost: (self.upgrades.kinetic_capacitor_boost() * cap_research_mult)
                .min(0.85),
            stage_three_level: if rockets_allowed {
                self.upgrades.stage_three_warp
            } else {
                0
            },
            stage_three_accel: self
                .upgrades
                .stage_three_accel(warp_mult * warp_stage_mult, self.active_core),
            stage_three_burn_duration: self.upgrades.stage_three_burn_duration() as f32,
            ring_resonance_level: self.prestige_upgrades.ring_resonance,
            ring_resonance_per_ring: self.prestige_upgrades.ring_resonance_per_ring(),
            prism_rings_enabled: self.prism_rings_enabled(),
            ring_energy_multiplier: self.ring_energy_multiplier(),
            landing_energy_multiplier: self.harmonic_research_mult(),
            global_energy_multiplier: self.global_energy_multiplier(),
            gravity_multiplier: gravity_mult,
            core_meteor_bonus_mult: self.active_core.meteor_bonus_mult()
                * cap_research_mult
                * self.current_cosmic_event.meteor_mult(),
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
                    stage_three_fired_this_arc: &mut self.stage_three_fired_this_arc,
                    collected_rings: &mut self.collected_rings,
                    rings_collected_this_arc: &mut self.rings_collected_this_arc,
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

        let mut auto_bought = Vec::new();
        if self.prestige_upgrades.auto_buyer >= 1 && self.auto_buyer_enabled {
            let cost_mult = self.upgrade_cost_multiplier();
            let eff_energy = self.energy / cost_mult;
            self.auto_buyer_cooldown = (self.auto_buyer_cooldown - dt as f64).max(0.0);
            if self.auto_buyer_cooldown <= 0.0
                && let Some(cheapest) = UpgradeId::ALL
                    .iter()
                    .copied()
                    .filter(|&id| self.upgrades.can_afford(id, eff_energy))
                    .min_by(|&a, &b| self.upgrades.cost(a).total_cmp(&self.upgrades.cost(b)))
                && self.buy_upgrade_bulk(cheapest, BulkMode::One) > 0
            {
                auto_bought.push(cheapest);
                self.auto_buyer_cooldown = AUTO_BUYER_INTERVAL_SEC;
            }
        }

        let mut challenges_completed = Vec::new();
        if let Some(ch) = self.active_challenge
            && self.run_best_altitude >= ch.target_altitude()
        {
            self.active_challenge = None;
            self.orb.max_charge = self.effective_max_charge();
            self.orb.charge = self.orb.charge.min(self.orb.max_charge as f64);
            if self.completed_challenges.insert(ch) {
                challenges_completed.push(ChallengeCompleteEvent {
                    id: ch,
                    name: ch.name(),
                    bonus_pct: (ch.energy_bonus() * 100.0).round() as u32,
                });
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
            challenges_completed,
            auto_bought,
            rocket_ignited: phys.rocket_ignited,
            stage_two_ignited: phys.stage_two_ignited,
            stage_three_ignited: phys.stage_three_ignited,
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

    /// Swaps the active Flight Core (`Pulse` / `Harvester` / `Slam`), adjusting max Charge cleanly.
    pub fn set_active_core(&mut self, core: FlightCore) {
        if self.active_core == core {
            return;
        }
        let old_max = self.orb.max_charge;
        self.active_core = core;
        let new_max = self.effective_max_charge();
        self.orb.max_charge = new_max;
        if new_max > old_max {
            self.orb.charge = (self.orb.charge + (new_max - old_max) as f64).min(new_max as f64);
        } else {
            self.orb.charge = self.orb.charge.min(new_max as f64);
        }
    }

    pub fn active_core(&self) -> FlightCore {
        self.active_core
    }

    /// Returns whether tapping right now will score a Perfect Bounce on the trampoline.
    pub fn trampoline_perfect_window(&self) -> bool {
        self.upgrades.trampoline >= 1
            && (self.trampoline_contact.is_active() || self.perfect_grace_remaining > 0.0)
    }

    fn effective_max_charge(&self) -> u32 {
        if self.active_challenge == Some(ChallengeId::SingleCharge) {
            1
        } else {
            self.upgrades
                .max_charge(self.prestige_upgrades.hyper_core, self.active_core)
        }
    }

    /// Spends 1 Charge to boost the orb upward and award immediate pulse energy.
    pub fn tap(&mut self) -> PulseEvent {
        if self.active_challenge == Some(ChallengeId::AfkAscent) || self.orb.charge < 1.0 {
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
        let warp_mult = self.prestige_upgrades.warp_thrust_mult()
            * self.research_thrust_mult()
            * self.current_cosmic_event.thrust_mult();
        let thrust = self.upgrades.tap_launch_speed(warp_mult);
        if self.orb.velocity_y <= 0.0 {
            self.orb.velocity_y = thrust;
            self.orb.squash_x = 0.72;
            if self.orb.altitude <= 0.01 {
                let target_peak = peak_altitude_for_launch_speed(thrust);
                self.arc_gravity = arc_gravity_for_peak(target_peak);
            }
        } else {
            // Constant-energy pulse addition (E_new = E_old + E_tap): prevents runaway velocity
            // pumping on high trampoline/rocket chains and establishes natural altitude cliffs!
            self.orb.velocity_y =
                (self.orb.velocity_y * self.orb.velocity_y + thrust * thrust).sqrt();
            if self.orb.altitude <= 0.01 {
                let target_peak = peak_altitude_for_launch_speed(self.orb.velocity_y);
                self.arc_gravity = self.arc_gravity.max(arc_gravity_for_peak(target_peak));
            }
        }

        if self.upgrades.booster_rocket >= 1
            && self.active_challenge != Some(ChallengeId::PureElastic)
            && self.orb.altitude <= 0.01
            && self.orb.rocket_burn_remaining <= 0.0
        {
            let dur = self.upgrades.rocket_burn_duration() as f32;
            self.orb.rocket_burn_remaining = dur;
            self.orb.rocket_burn_duration = dur;
            self.orb.stage_two_active = false;
            self.orb.stage_three_active = false;
        }

        let perfect_mult = if is_perfect {
            2.0 * self.active_core.perfect_energy_mult() * self.harmonic_research_mult()
        } else {
            1.0
        };
        let pulse_energy = (self.upgrades.impact_base_value() * 0.20).max(0.20)
            * perfect_mult
            * self.combo_multiplier()
            * self.global_energy_multiplier()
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

    fn upgrade_cost_multiplier(&self) -> f64 {
        self.active_challenge
            .map_or(1.0, ChallengeId::cost_multiplier)
    }

    /// Attempts to purchase multiple levels of `id` according to `mode`, returning levels purchased.
    pub fn buy_upgrade_bulk(&mut self, id: UpgradeId, mode: BulkMode) -> u32 {
        let cost_mult = self.upgrade_cost_multiplier();
        let (count, base_cost, can_afford) =
            self.upgrades.bulk_quote(id, self.energy / cost_mult, mode);
        let cost = base_cost * cost_mult;
        if !can_afford || count == 0 || self.energy + 1e-9 < cost {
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
                self.orb.max_charge = self.effective_max_charge();
                self.orb.charge = (self.orb.charge + count as f64).min(self.orb.max_charge as f64);
            }
            UpgradeId::TapThrust
            | UpgradeId::ImpactValue
            | UpgradeId::AutoPulse
            | UpgradeId::BoosterRocket
            | UpgradeId::OrbitalDrones
            | UpgradeId::StageTwoBooster
            | UpgradeId::KineticCapacitor
            | UpgradeId::StageThreeWarp => {}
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

    /// Returns whether the current run has reached `PRESTIGE_MIN_ALTITUDE` (`2.5km`).
    pub fn can_prestige(&self) -> bool {
        self.run_best_altitude >= PRESTIGE_MIN_ALTITUDE
    }

    /// Returns the number of Starlight Shards that would be awarded by prestiging right now.
    pub fn pending_prestige_shards(&self) -> u64 {
        if self.run_best_altitude < PRESTIGE_MIN_ALTITUDE {
            0
        } else {
            let research_mult = if self.has_research(ResearchId::DeepSpaceTelemetry) {
                1.50
            } else {
                1.0
            };
            (((self.run_best_altitude / 1_250.0).powf(0.58)
                * (1.0 + (self.run_total_energy.max(1.0).log10() / 7.5)))
                * research_mult)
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
        self.stage_three_fired_this_arc = false;
        self.collected_rings.fill(false);
        self.rings_collected_this_arc = 0;
        self.peak_meteor_intensity = 0.0;
        self.auto_pulse_cooldown = 0.0;
        self.auto_buyer_cooldown = 0.0;

        let preserved_best = self.orb.best_altitude;
        let max_charge = self
            .upgrades
            .max_charge(self.prestige_upgrades.hyper_core, self.active_core);
        self.orb = OrbState {
            max_charge,
            charge: max_charge as f64,
            best_altitude: preserved_best,
            ..OrbState::default()
        };

        if self.prestige_upgrades.meteor_mastery >= 1 || self.void_relics.astral_headstart >= 1 {
            self.upgrades.trampoline = 1;
        }
        if self.void_relics.astral_headstart >= 1 {
            self.upgrades.auto_pulse = 1;
            self.upgrades.booster_rocket = 1;
        }
        self.orb.max_charge = self.effective_max_charge();
        self.orb.charge = self.orb.max_charge as f64;

        self.evaluate_milestones();

        shards
    }

    /// Returns whether the player has reached `1Mm` for a 2nd-layer Cosmic Fold prestige.
    pub fn can_cosmic_fold(&self) -> bool {
        self.orb.best_altitude >= COSMIC_FOLD_MIN_ALTITUDE
            || self.run_best_altitude >= COSMIC_FOLD_MIN_ALTITUDE
    }

    /// Void Prisms that would be awarded by performing a Cosmic Fold right now.
    pub fn pending_void_prisms(&self) -> u64 {
        let best = self.orb.best_altitude.max(self.run_best_altitude);
        if best < COSMIC_FOLD_MIN_ALTITUDE {
            0
        } else {
            ((best / 500_000.0).powf(0.50) * (1.0 + self.prestige_count as f64 * 0.25))
                .floor()
                .max(1.0) as u64
        }
    }

    /// Performs a 2nd-layer Cosmic Fold prestige, awarding Void Prisms and resetting runs & Starlight Shards.
    pub fn cosmic_fold(&mut self) -> u64 {
        if !self.can_cosmic_fold() {
            return 0;
        }
        let prisms = self.pending_void_prisms();
        self.void_prisms = self.void_prisms.saturating_add(prisms);
        self.cosmic_fold_count = self.cosmic_fold_count.saturating_add(1);

        self.energy = 0.0;
        self.run_total_energy = 0.0;
        self.total_bounces = 0;
        self.run_best_altitude = 0.0;
        self.starlight_shards = 0;
        self.prestige_count = 0;
        self.upgrades = UpgradeState::default();
        self.prestige_upgrades = PrestigeUpgradeState::default();
        self.active_challenge = None;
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
        self.stage_three_fired_this_arc = false;
        self.collected_rings.fill(false);
        self.rings_collected_this_arc = 0;
        self.peak_meteor_intensity = 0.0;

        if self.void_relics.astral_headstart >= 1 {
            self.upgrades.trampoline = 1;
            self.upgrades.auto_pulse = 1;
            self.upgrades.booster_rocket = 1;
        }

        let preserved_best = self.orb.best_altitude;
        let max_charge = self.effective_max_charge();
        self.orb = OrbState {
            max_charge,
            charge: max_charge as f64,
            best_altitude: preserved_best,
            ..OrbState::default()
        };
        prisms
    }

    pub fn void_prisms(&self) -> u64 {
        self.void_prisms
    }

    pub fn cosmic_fold_count(&self) -> u32 {
        self.cosmic_fold_count
    }

    pub fn echo_orb_level(&self) -> u32 {
        self.void_relics.echo_orb
    }

    pub fn void_relics(&self) -> Vec<VoidRelicView> {
        VoidRelicId::ALL
            .iter()
            .map(|&id| self.void_relics.view(id, self.void_prisms))
            .collect()
    }

    pub fn buy_void_relic(&mut self, id: VoidRelicId) -> bool {
        if !self.void_relics.can_afford(id, self.void_prisms) {
            return false;
        }
        let cost = self.void_relics.cost_prisms(id);
        self.void_prisms -= cost;
        self.void_relics.increment(id);
        if id == VoidRelicId::AstralHeadstart {
            self.upgrades.trampoline = self.upgrades.trampoline.max(1);
            self.upgrades.auto_pulse = self.upgrades.auto_pulse.max(1);
            self.upgrades.booster_rocket = self.upgrades.booster_rocket.max(1);
        }
        true
    }

    /// Starts a Cosmic Challenge (resets current run while keeping Shards, Relics, Milestones & Research).
    pub fn start_challenge(&mut self, id: ChallengeId) {
        self.active_challenge = Some(id);
        self.energy = 0.0;
        self.run_total_energy = 0.0;
        self.run_best_altitude = 0.0;
        self.upgrades = UpgradeState::default();
        self.eps = RollingEps::default();
        self.arc_gravity = GRAVITY;
        self.trampoline_contact = TrampolineContactState::default();
        self.bounce_streak = 0;
        self.collected_rings.fill(false);
        self.rings_collected_this_arc = 0;
        if id == ChallengeId::AfkAscent {
            // Give Trampoline + Auto-Thruster starter kit so AFK Ascent is immediately playable!
            self.upgrades.trampoline = 1;
            self.upgrades.auto_pulse = 1;
        } else if self.prestige_upgrades.meteor_mastery >= 1 && id != ChallengeId::FreefallSprint {
            self.upgrades.trampoline = 1;
        }
        let preserved_best = self.orb.best_altitude;
        let max_charge = self.effective_max_charge();
        self.orb = OrbState {
            max_charge,
            charge: max_charge as f64,
            best_altitude: preserved_best,
            ..OrbState::default()
        };
    }

    pub fn exit_challenge(&mut self) {
        self.active_challenge = None;
        self.orb.max_charge = self.effective_max_charge();
        self.orb.charge = self.orb.charge.min(self.orb.max_charge as f64);
    }

    pub fn active_challenge(&self) -> Option<ChallengeId> {
        self.active_challenge
    }

    pub fn challenges(&self) -> Vec<ChallengeView> {
        ChallengeId::ALL
            .iter()
            .map(|&id| {
                ChallengeView::build(
                    id,
                    self.completed_challenges.contains(&id),
                    self.active_challenge == Some(id),
                )
            })
            .collect()
    }

    pub fn completed_challenge_count(&self) -> usize {
        self.completed_challenges.len()
    }

    pub fn challenge_energy_multiplier(&self) -> f64 {
        let sum: f64 = self
            .completed_challenges
            .iter()
            .map(|c| c.energy_bonus())
            .sum();
        1.0 + sum
    }

    /// Current completed stage (`0..=5`) of the Astral Beacon endgame finale monument.
    pub fn astral_beacon_stage(&self) -> u32 {
        self.astral_beacon_stage
    }

    pub fn astral_beacon_complete(&self) -> bool {
        self.astral_beacon_stage >= ASTRAL_BEACON_MAX_STAGE
    }

    pub fn astral_beacon_multiplier(&self) -> f64 {
        1.0 + 0.50 * (self.astral_beacon_stage as f64)
    }

    pub fn can_build_astral_beacon(&self) -> bool {
        if self.astral_beacon_stage >= ASTRAL_BEACON_MAX_STAGE {
            return false;
        }
        let cost = astral_beacon_stage_cost(self.astral_beacon_stage);
        let alt_ok = if self.astral_beacon_stage == ASTRAL_BEACON_MAX_STAGE - 1 {
            self.orb.best_altitude >= ASTRAL_BEACON_FINAL_ALTITUDE
        } else {
            true
        };
        alt_ok && self.energy.is_finite() && self.energy >= cost
    }

    pub fn build_astral_beacon_stage(&mut self) -> bool {
        if !self.can_build_astral_beacon() {
            return false;
        }
        let cost = astral_beacon_stage_cost(self.astral_beacon_stage);
        self.energy = (self.energy - cost).max(0.0);
        self.astral_beacon_stage = (self.astral_beacon_stage + 1).min(ASTRAL_BEACON_MAX_STAGE);
        true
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
                self.orb.max_charge = self.effective_max_charge();
                self.orb.charge = (self.orb.charge + 2.0).min(self.orb.max_charge as f64);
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
            PrestigeUpgradeId::WarpThrust
            | PrestigeUpgradeId::StarlightYield
            | PrestigeUpgradeId::RingResonance => {}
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

    fn evaluate_milestones(&mut self) -> Vec<MilestoneUnlockEvent> {
        let mut unlocked_now = Vec::new();
        for id in MilestoneId::ALL {
            if self.unlocked_milestones.contains(&id) {
                continue;
            }
            let met = match id {
                MilestoneId::FirstFlight => self.orb.best_altitude >= 25.0,
                MilestoneId::CloudBreaker => self.orb.best_altitude >= 100.0,
                MilestoneId::HorizonSeeker => self.orb.best_altitude >= PRESTIGE_MIN_ALTITUDE,
                MilestoneId::OrbitalVelocity => {
                    self.orb.best_altitude >= STAGE_THREE_TRIGGER_ALTITUDE
                }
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
                        PRESTIGE_MIN_ALTITUDE,
                        format!(
                            "{} / 2.5km",
                            format_altitude(self.orb.best_altitude.min(PRESTIGE_MIN_ALTITUDE))
                        ),
                    ),
                    MilestoneId::OrbitalVelocity => (
                        self.orb.best_altitude,
                        STAGE_THREE_TRIGGER_ALTITUDE,
                        format!(
                            "{} / 10km",
                            format_altitude(
                                self.orb.best_altitude.min(STAGE_THREE_TRIGGER_ALTITUDE)
                            )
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

        let offline_cap = if self.has_research(ResearchId::OfflineVault) {
            OFFLINE_MAX_SECS + 4 * 3600
        } else {
            OFFLINE_MAX_SECS
        };
        let capped_secs = raw_elapsed.min(offline_cap);
        let offline_research_mult = if self.has_research(ResearchId::OfflineVault) {
            1.25
        } else {
            1.0
        };
        let zone_mult = sky_zone_for_altitude(self.orb.best_altitude).multiplier;
        let base_drone_eps = self
            .upgrades
            .drone_base_eps(self.run_best_altitude.max(10.0) * 0.45, self.active_core)
            * self.drone_research_mult()
            * zone_mult
            * self.prestige_upgrades.starlight_yield_mult()
            * self.milestone_energy_multiplier();
        let auto_baseline_eps = if self.upgrades.trampoline >= 1 && self.upgrades.auto_pulse >= 1 {
            let ref_peak = self.run_best_altitude.max(12.0);
            let peak_factor = (ref_peak / 3.5).max(0.35).powf(0.90);
            (self.upgrades.impact_base_value()
                * peak_factor
                * self.upgrades.trampoline_multiplier()
                * zone_mult
                * self.prestige_upgrades.starlight_yield_mult()
                * self.milestone_energy_multiplier())
                / 7.0
        } else {
            0.0
        };

        let offline_rate = ((self.last_eps_snapshot * 0.55)
            .max(base_drone_eps + auto_baseline_eps))
            * self.active_core.offline_mult()
            * offline_research_mult;
        let gained = offline_rate * (capped_secs as f64);
        if !gained.is_finite() || gained <= 0.0 {
            return OfflineReport::default();
        }

        // Advance Overdrive timer while offline too
        if self.overdrive_remaining_secs > 0.0 {
            self.overdrive_remaining_secs =
                (self.overdrive_remaining_secs - capped_secs as f64).max(0.0);
        }

        self.energy += gained;
        self.total_energy += gained;
        self.run_total_energy += gained;
        self.last_eps_snapshot = offline_rate;
        self.last_offline_energy_gained = gained;

        OfflineReport {
            elapsed_secs: capped_secs,
            energy_gained: gained,
        }
    }

    /// Doubles the most recently claimed offline earnings once (rewarded-ad / Cosmic Pass hook).
    pub fn claim_offline_double_bonus(&mut self) -> f64 {
        let bonus = self.last_offline_energy_gained;
        if bonus <= 0.0 {
            return 0.0;
        }
        self.last_offline_energy_gained = 0.0;
        self.energy += bonus;
        self.total_energy += bonus;
        self.run_total_energy += bonus;
        bonus
    }

    /// Updates wall-clock Cosmic Event and completes any finished Research Lab projects.
    pub fn tick_clock(&mut self, now_unix_secs: u64) -> Vec<ResearchCompleteEvent> {
        if now_unix_secs > 0 {
            let (ev, rem) = CosmicEventId::for_timestamp(now_unix_secs);
            self.current_cosmic_event = ev;
            self.cosmic_event_remaining_secs = rem;
        }

        let mut completed_now = Vec::new();
        let mut still_active = Vec::with_capacity(self.active_research.len());
        for act in self.active_research.drain(..) {
            if act.is_complete(now_unix_secs) {
                if self.completed_research.insert(act.id) {
                    completed_now.push(ResearchCompleteEvent {
                        id: act.id,
                        name: act.id.name(),
                    });
                }
            } else {
                still_active.push(act);
            }
        }
        self.active_research = still_active;
        completed_now
    }

    /// Starts a real-time Research Lab project if affordable, not completed, and a slot is free.
    pub fn start_research(&mut self, id: ResearchId, now_unix_secs: u64) -> bool {
        if self.completed_research.contains(&id)
            || self.active_research.iter().any(|a| a.id == id)
            || self.active_research.len() >= self.max_research_slots()
        {
            return false;
        }
        let cost = id.cost_energy();
        if !self.energy.is_finite() || self.energy < cost {
            return false;
        }
        self.energy = (self.energy - cost).max(0.0);
        let dur = ((id.base_duration_secs() as f64) * self.void_relics.lab_duration_scale())
            .round()
            .max(10.0) as u64;
        self.active_research.push(ActiveResearch {
            id,
            started_unix_secs: now_unix_secs,
            duration_secs: dur,
        });
        true
    }

    pub fn research_projects(&self, now_unix_secs: u64) -> Vec<ResearchView> {
        let has_slot = self.active_research.len() < self.max_research_slots();
        let dur_scale = self.void_relics.lab_duration_scale();
        ResearchId::ALL
            .iter()
            .map(|&id| {
                let completed = self.completed_research.contains(&id);
                let active = self.active_research.iter().copied().find(|a| a.id == id);
                ResearchView::build(
                    id,
                    completed,
                    active,
                    self.energy,
                    has_slot,
                    dur_scale,
                    now_unix_secs,
                )
            })
            .collect()
    }

    pub fn has_research(&self, id: ResearchId) -> bool {
        self.completed_research.contains(&id)
    }

    pub fn max_research_slots(&self) -> usize {
        if self.has_research(ResearchId::LabMultiplexer) {
            2
        } else {
            1
        }
    }

    pub fn active_research_count(&self) -> usize {
        self.active_research.len()
    }

    pub fn completed_research_count(&self) -> usize {
        self.completed_research.len()
    }

    /// Activates or extends `+50% Overdrive Energy` boost (capped at 8 hours).
    pub fn activate_overdrive(&mut self, duration_secs: f64) {
        if duration_secs.is_finite() && duration_secs > 0.0 {
            self.overdrive_remaining_secs =
                (self.overdrive_remaining_secs + duration_secs).min(MAX_OVERDRIVE_SECS);
        }
    }

    pub fn overdrive_remaining_secs(&self) -> f64 {
        self.overdrive_remaining_secs
    }

    pub fn current_cosmic_event(&self) -> (CosmicEventId, u64) {
        (self.current_cosmic_event, self.cosmic_event_remaining_secs)
    }

    pub fn total_playtime_secs(&self) -> f64 {
        self.total_playtime_secs
    }

    fn research_thrust_mult(&self) -> f64 {
        if self.has_research(ResearchId::CryoThrusters) {
            1.25
        } else {
            1.0
        }
    }

    fn drone_research_mult(&self) -> f64 {
        if self.has_research(ResearchId::DroneOverclock) {
            1.80
        } else {
            1.0
        }
    }

    fn harmonic_research_mult(&self) -> f64 {
        if self.has_research(ResearchId::HarmonicResonance) {
            1.50
        } else {
            1.0
        }
    }

    fn prism_rings_enabled(&self) -> bool {
        self.prestige_upgrades.ring_resonance >= 1
            || self.has_research(ResearchId::PrismMagnetics)
            || self.current_cosmic_event == CosmicEventId::PrismDrift
    }

    fn ring_energy_multiplier(&self) -> f64 {
        let research = if self.has_research(ResearchId::PrismMagnetics) {
            1.50
        } else {
            1.0
        };
        research * self.current_cosmic_event.ring_energy_mult()
    }

    fn global_energy_multiplier(&self) -> f64 {
        let od = if self.overdrive_remaining_secs > 0.0 {
            OVERDRIVE_ENERGY_MULT
        } else {
            1.0
        };
        od * self.current_cosmic_event.global_energy_mult()
            * self.void_relics.echo_orb_energy_mult()
            * self.challenge_energy_multiplier()
            * self.astral_beacon_multiplier()
    }

    /// Returns a clear, motivating "Next Goal" cliff guide string for the HUD.
    pub fn next_goal_text(&self) -> String {
        let unlock_order = [
            UpgradeId::Trampoline,
            UpgradeId::AutoPulse,
            UpgradeId::BoosterRocket,
            UpgradeId::OrbitalDrones,
            UpgradeId::StageTwoBooster,
            UpgradeId::KineticCapacitor,
        ];
        for id in unlock_order {
            if self.upgrades.level(id) == 0 {
                return format!(
                    "NEXT CLIFF: {} ({} ⚡)",
                    id.name(),
                    format_number(self.upgrades.cost(id))
                );
            }
        }
        if self.prestige_count == 0 && !self.can_prestige() {
            return format!(
                "NEXT GOAL: Horizon Shift ({} / 2.5km)",
                format_altitude(self.run_best_altitude)
            );
        }
        if self.can_prestige() && self.prestige_count == 0 {
            return format!(
                "READY: Horizon Shift (+{} ★ Shards)",
                self.pending_prestige_shards()
            );
        }
        if self.upgrades.level(UpgradeId::StageThreeWarp) == 0 {
            return format!(
                "NEXT CLIFF: Stage-3 Warp Core ({} ⚡)",
                format_number(
                    self.upgrades.cost(UpgradeId::StageThreeWarp) * self.upgrade_cost_multiplier()
                )
            );
        }
        if let Some(ch) = self.active_challenge {
            return format!(
                "CHALLENGE: {} ({} / {})",
                ch.name(),
                format_altitude(self.run_best_altitude),
                format_altitude(ch.target_altitude())
            );
        }
        if self.cosmic_fold_count == 0 && !self.can_cosmic_fold() {
            return format!(
                "NEXT GOAL: Cosmic Fold ({} / 1.00Mm)",
                format_altitude(self.orb.best_altitude.max(self.run_best_altitude))
            );
        }
        if self.cosmic_fold_count == 0 && self.can_cosmic_fold() {
            return format!(
                "READY: Cosmic Fold (+{} ◈ Void Prisms)",
                self.pending_void_prisms()
            );
        }
        if self.astral_beacon_stage < ASTRAL_BEACON_MAX_STAGE {
            return format!(
                "MONUMENT: Astral Beacon Stage {}/{} ({} ⚡)",
                self.astral_beacon_stage + 1,
                ASTRAL_BEACON_MAX_STAGE,
                format_number(astral_beacon_stage_cost(self.astral_beacon_stage))
            );
        }
        if let Some(nz) = self.next_sky_zone() {
            return format!(
                "NEXT ZONE: {} ({})",
                nz.name,
                format_altitude(nz.min_altitude)
            );
        }
        "ASTRAL BEACON LIT • INFINITE VAPOR".to_string()
    }

    pub fn bounce_streak(&self) -> u32 {
        self.bounce_streak
    }

    pub fn combo_multiplier(&self) -> f64 {
        let base_cap: u32 = if self.has_research(ResearchId::StreakStabilizer) {
            45
        } else {
            25
        };
        let cap1 = base_cap.saturating_add(self.void_relics.extra_streak_cap());
        let first_tier = self.bounce_streak.min(cap1) as f64 * 0.10;
        let second_tier = self.bounce_streak.saturating_sub(cap1).min(50) as f64 * 0.03;
        1.0 + first_tier + second_tier
    }

    pub fn drone_eps(&self) -> f64 {
        let base = self
            .upgrades
            .drone_base_eps(self.orb.altitude, self.active_core);
        if base <= 0.0 {
            return 0.0;
        }
        let zone_mult = sky_zone_for_altitude(self.orb.best_altitude).multiplier;
        base * self.drone_research_mult()
            * zone_mult
            * self.combo_multiplier()
            * self.global_energy_multiplier()
            * self.prestige_upgrades.starlight_yield_mult()
            * self.milestone_energy_multiplier()
    }

    /// Returns all floating Sky Rings (including Golden Prism status) for the current arc.
    pub fn sky_rings(&self) -> Vec<SkyRingView> {
        let res_lv = self
            .prestige_upgrades
            .ring_resonance
            .max(u32::from(self.prism_rings_enabled()));
        SKY_RING_ALTITUDES
            .iter()
            .enumerate()
            .map(|(index, &altitude)| SkyRingView {
                index,
                altitude,
                collected: self.collected_rings[index],
                is_prism: is_prism_ring_index(index, res_lv),
            })
            .collect()
    }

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

    pub fn kinetic_capacitor_level(&self) -> u32 {
        self.upgrades.kinetic_capacitor
    }

    pub fn stage_three_level(&self) -> u32 {
        self.upgrades.stage_three_warp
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
        let eff_energy = self.energy / self.upgrade_cost_multiplier();
        UpgradeId::ALL
            .iter()
            .filter(|&&id| self.upgrades.can_afford(id, eff_energy))
            .count() as u32
    }

    pub fn upgrades(&self) -> Vec<UpgradeView> {
        self.upgrades_for_bulk(BulkMode::One)
    }

    pub fn upgrades_for_bulk(&self, mode: BulkMode) -> Vec<UpgradeView> {
        let cost_mult = self.upgrade_cost_multiplier();
        let eff_energy = self.energy / cost_mult;
        UpgradeId::ALL
            .iter()
            .map(|&id| {
                let mut v = self.upgrades.view(
                    id,
                    eff_energy,
                    self.prestige_upgrades,
                    self.active_core,
                    mode,
                );
                if (cost_mult - 1.0).abs() > 1e-6 {
                    v.cost *= cost_mult;
                    v.cost_formatted = format_number(v.cost);
                }
                v
            })
            .collect()
    }

    pub fn to_save_json(&self) -> Result<String, String> {
        self.to_save_json_at(self.last_saved_unix_secs)
    }

    pub fn to_save_json_at(&self, now_unix_secs: u64) -> Result<String, String> {
        let mut unlocked: Vec<String> = self
            .unlocked_milestones
            .iter()
            .map(|m| m.as_key().to_string())
            .collect();
        unlocked.sort();

        let mut completed_res: Vec<String> = self
            .completed_research
            .iter()
            .map(|r| r.as_key().to_string())
            .collect();
        completed_res.sort();

        let mut completed_ch: Vec<String> = self
            .completed_challenges
            .iter()
            .map(|c| c.as_key().to_string())
            .collect();
        completed_ch.sort();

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
            kinetic_capacitor: self.upgrades.kinetic_capacitor,
            stage_three_warp: self.upgrades.stage_three_warp,
            starlight_shards: self.starlight_shards,
            prestige_count: self.prestige_count,
            warp_thrust: self.prestige_upgrades.warp_thrust,
            starlight_yield: self.prestige_upgrades.starlight_yield,
            hyper_core: self.prestige_upgrades.hyper_core,
            meteor_mastery: self.prestige_upgrades.meteor_mastery,
            auto_buyer: self.prestige_upgrades.auto_buyer,
            ring_resonance: self.prestige_upgrades.ring_resonance,
            auto_buyer_enabled: self.auto_buyer_enabled(),
            active_core: self.active_core,
            perfect_bounces_total: self.perfect_bounces_total,
            total_rings_collected: self.total_rings_collected,
            best_streak: self.best_streak,
            best_meteor_mult: self.best_meteor_mult,
            unlocked_milestones: unlocked,
            completed_research: completed_res,
            active_research: self.active_research.clone(),
            overdrive_remaining_secs: self.overdrive_remaining_secs,
            total_playtime_secs: self.total_playtime_secs,
            void_prisms: self.void_prisms,
            cosmic_fold_count: self.cosmic_fold_count,
            echo_orb: self.void_relics.echo_orb,
            chrono_lab: self.void_relics.chrono_lab,
            infinite_streak: self.void_relics.infinite_streak,
            astral_headstart: self.void_relics.astral_headstart,
            active_challenge: self.active_challenge,
            completed_challenges: completed_ch,
            astral_beacon_stage: self.astral_beacon_stage,
            last_saved_unix_secs: now_unix_secs,
            last_eps_snapshot: eps_snap,
        };
        payload.to_json()
    }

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
            kinetic_capacitor: data.kinetic_capacitor,
            stage_three_warp: data.stage_three_warp,
        };
        let prestige_upgrades = PrestigeUpgradeState {
            warp_thrust: data.warp_thrust,
            starlight_yield: data.starlight_yield,
            hyper_core: data.hyper_core,
            meteor_mastery: data.meteor_mastery,
            ring_resonance: data.ring_resonance,
            auto_buyer: data.auto_buyer,
        };
        let void_relics = VoidRelicState {
            echo_orb: data.echo_orb,
            chrono_lab: data.chrono_lab,
            infinite_streak: data.infinite_streak,
            astral_headstart: data.astral_headstart.min(1),
        };

        let max_charge = if data.active_challenge == Some(ChallengeId::SingleCharge) {
            1
        } else {
            upgrades.max_charge(prestige_upgrades.hyper_core, data.active_core)
        };
        let highest_zone_index = sky_zone_for_altitude(data.best_altitude).index;
        let unlocked_milestones: HashSet<MilestoneId> = data
            .unlocked_milestones
            .iter()
            .filter_map(|k| MilestoneId::from_key(k))
            .collect();
        let completed_research: HashSet<ResearchId> = data
            .completed_research
            .iter()
            .filter_map(|k| ResearchId::from_key(k))
            .collect();
        let completed_challenges: HashSet<ChallengeId> = data
            .completed_challenges
            .iter()
            .filter_map(|k| ChallengeId::from_key(k))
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
            void_prisms: data.void_prisms,
            cosmic_fold_count: data.cosmic_fold_count,
            upgrades,
            prestige_upgrades,
            void_relics,
            active_challenge: data.active_challenge,
            completed_challenges,
            astral_beacon_stage: data.astral_beacon_stage.min(ASTRAL_BEACON_MAX_STAGE),
            active_core: data.active_core,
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
                stage_three_active: false,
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
            completed_research,
            active_research: data.active_research,
            current_cosmic_event: CosmicEventId::SolarWind,
            cosmic_event_remaining_secs: COSMIC_EVENT_WINDOW_SECS,
            overdrive_remaining_secs: data.overdrive_remaining_secs,
            last_offline_energy_gained: 0.0,
            total_playtime_secs: data.total_playtime_secs,
            trampoline_flex: 0.0,
            trampoline_flex_vel: 0.0,
            peak_emitted_this_arc: false,
            arc_beat_record: false,
            stage_two_fired_this_arc: false,
            stage_three_fired_this_arc: false,
            collected_rings: [false; SKY_RING_ALTITUDES.len()],
            rings_collected_this_arc: 0,
            peak_meteor_intensity: 0.0,
            highest_zone_index,
            auto_pulse_cooldown: 0.0,
            last_saved_unix_secs: data.last_saved_unix_secs,
            last_eps_snapshot: data.last_eps_snapshot,
        };
        sim.evaluate_milestones();
        Ok(sim)
    }

    pub fn load_or_default(json: &str) -> Self {
        Self::from_save_json(json).unwrap_or_default()
    }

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
    fn initial_state_balanced_opening_and_core_swaps() {
        let mut sim = Simulation::default();
        assert_eq!(sim.active_core(), FlightCore::Pulse);
        assert_eq!(sim.orb().max_charge, BASE_MAX_CHARGE + 1); // Pulse Core grants +1 Charge
        assert_eq!(sim.upgrades().len(), 10);
        assert_eq!(sim.prestige_upgrades().len(), 6);
        assert_eq!(sim.milestones().len(), 10);

        // Opening bounce should earn ~3-6 Energy (cannot immediately buy TapThrust 25 or Trampoline 200!)
        for _ in 0..5 {
            assert!(sim.tap().succeeded);
        }
        for _ in 0..300 {
            sim.step(1.0 / 60.0);
        }
        assert!(
            sim.energy() > 2.0 && sim.energy() < 10.0,
            "expected grounded opening bounce energy between 2 and 10, got {:.2}",
            sim.energy()
        );
        assert!(!sim.buy_upgrade(UpgradeId::TapThrust));
        assert!(!sim.buy_upgrade(UpgradeId::Trampoline));

        // Swapping Flight Core adjusts max_charge cleanly
        sim.set_active_core(FlightCore::Harvester);
        assert_eq!(sim.orb().max_charge, BASE_MAX_CHARGE);
        sim.set_active_core(FlightCore::Slam);
        assert_eq!(sim.active_core(), FlightCore::Slam);
        sim.set_active_core(FlightCore::Pulse);
        assert_eq!(sim.orb().max_charge, BASE_MAX_CHARGE + 1);
    }

    #[test]
    fn kinetic_capacitor_slingshot_and_stage_three_warp_and_prism_rings() {
        let mut sim = Simulation::new();
        seed_energy(&mut sim, 1e12);
        sim.starlight_shards = 100;
        assert!(sim.buy_upgrade(UpgradeId::Trampoline));
        assert!(sim.buy_upgrade(UpgradeId::KineticCapacitor));
        assert!(sim.buy_upgrade(UpgradeId::StageThreeWarp));
        assert!(sim.buy_prestige_upgrade(PrestigeUpgradeId::RingResonance));

        // Drop from 300m to trigger Meteor Slam -> Kinetic Capacitor slingshot rebound!
        sim.orb.altitude = 300.0;
        sim.orb.current_peak = 300.0;
        let mut saw_cap_boost = false;
        let mut saw_prism_ring = false;
        for _ in 0..300 {
            let out = sim.step(1.0 / 60.0);
            for r in &out.rings {
                if r.is_prism {
                    saw_prism_ring = true;
                }
            }
            for l in &out.landings {
                if l.capacitor_boost_pct >= 10 {
                    saw_cap_boost = true;
                }
            }
        }
        assert!(saw_prism_ring, "expected Golden Prism Ring at 140m");
        assert!(
            saw_cap_boost,
            "expected Kinetic Capacitor slingshot boost on meteor slam"
        );

        // Climb past 10km to trigger Stage-3 Warp Core!
        sim.orb.altitude = 9_900.0;
        sim.orb.velocity_y = 500.0;
        sim.orb.current_peak = 9_900.0;
        let mut saw_stage_three = false;
        for _ in 0..120 {
            let out = sim.step(1.0 / 60.0);
            if out.stage_three_ignited || sim.orb().stage_three_active {
                saw_stage_three = true;
                break;
            }
        }
        assert!(
            saw_stage_three,
            "expected Stage-3 Warp Core ignition past 10km"
        );
    }

    #[test]
    fn prestige_requires_2500m_and_save_v4_to_v5_migrates_cleanly() {
        let mut sim = Simulation::new();
        sim.orb.altitude = 1_200.0;
        sim.orb.current_peak = 1_200.0;
        sim.step(1.0 / 60.0);
        assert!(
            !sim.can_prestige(),
            "should NOT allow prestige at 1.2km (gate is 2.5km)"
        );

        sim.orb.altitude = 2_600.0;
        sim.orb.current_peak = 2_600.0;
        sim.step(1.0 / 60.0);
        assert!(sim.can_prestige());
        assert!(sim.prestige() >= 1);

        // Save/load preserves active_core and new upgrades
        seed_energy(&mut sim, 1e9);
        assert!(sim.buy_upgrade(UpgradeId::KineticCapacitor));
        sim.set_active_core(FlightCore::Slam);
        let json = sim.to_save_json_at(1_700_000_000).expect("save v5");
        let restored = Simulation::from_save_json(&json).expect("load v5");
        assert_eq!(restored.active_core(), FlightCore::Slam);
        assert_eq!(restored.kinetic_capacitor_level(), 1);

        // v4 migration still succeeds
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
        let migrated = Simulation::from_save_json(v4_save).expect("v4 migration");
        assert_eq!(migrated.active_core(), FlightCore::Pulse);
        assert_eq!(migrated.trampoline_level(), 2);
    }

    #[test]
    fn symmetric_parabolic_gravity_and_trampoline_coupled_contact() {
        let mut sim = Simulation::new();
        seed_energy(&mut sim, 500.0);
        assert!(sim.buy_upgrade(UpgradeId::Trampoline));
        assert!(sim.buy_upgrade(UpgradeId::TapThrust));
        for _ in 0..5 {
            assert!(sim.tap().succeeded);
        }

        let mut saw_contact = false;
        let mut saw_launch = false;
        let mut peaks = Vec::new();
        for _ in 0..1800 {
            let out = sim.step(1.0 / 60.0);
            if !out.landings.is_empty() {
                peaks.push(out.landings[0].peak_altitude);
            }
            if sim.orb().trampoline_contact > 0.05 {
                saw_contact = true;
                assert!((sim.trampoline_flex() - sim.orb().trampoline_contact).abs() < 1e-5);
            }
            if saw_contact && sim.orb().velocity_y > 0.0 {
                saw_launch = true;
            }
        }
        assert!(saw_contact && saw_launch);
        assert!(peaks.len() >= 3);
        // Trampoline Lv 1 keeps 55% height
        let ratio = peaks[1] / peaks[0];
        assert!((ratio - 0.55).abs() < 0.02, "got ratio {ratio:.3}");
    }

    #[test]
    fn research_lab_wall_clock_cosmic_events_overdrive_and_next_goal() {
        let mut sim = Simulation::new();
        assert!(sim.next_goal_text().contains("Vapor Trampoline"));
        assert_eq!(sim.max_research_slots(), 1);

        // Start Cryo Thrusters (500 ⚡, 5m = 300s)
        seed_energy(&mut sim, 600_000.0);
        let t0 = 1_700_000_000_u64;
        assert!(sim.start_research(ResearchId::CryoThrusters, t0));
        assert_eq!(sim.active_research_count(), 1);
        // Second project blocked until slot frees or LabMultiplexer completes
        assert!(!sim.start_research(ResearchId::OfflineVault, t0));

        // 150s later -> still in progress
        assert!(sim.tick_clock(t0 + 150).is_empty());
        assert!(!sim.has_research(ResearchId::CryoThrusters));

        // 300s later -> completes!
        let done = sim.tick_clock(t0 + 300);
        assert_eq!(done.len(), 1);
        assert_eq!(done[0].id, ResearchId::CryoThrusters);
        assert!(sim.has_research(ResearchId::CryoThrusters));

        // Complete LabMultiplexer -> 2 concurrent slots!
        assert!(sim.start_research(ResearchId::LabMultiplexer, t0 + 300));
        let done2 = sim.tick_clock(t0 + 300 + 5400);
        assert_eq!(done2.len(), 1);
        assert_eq!(sim.max_research_slots(), 2);

        // Cosmic Event rotates cleanly across 2-hour buckets
        let (ev0, _) = CosmicEventId::for_timestamp(0);
        let (ev1, _) = CosmicEventId::for_timestamp(COSMIC_EVENT_WINDOW_SECS);
        let (ev2, _) = CosmicEventId::for_timestamp(COSMIC_EVENT_WINDOW_SECS * 2);
        let (ev3, _) = CosmicEventId::for_timestamp(COSMIC_EVENT_WINDOW_SECS * 3);
        assert_eq!(ev0, CosmicEventId::SolarWind);
        assert_eq!(ev1, CosmicEventId::MeteorShower);
        assert_eq!(ev2, CosmicEventId::PrismDrift);
        assert_eq!(ev3, CosmicEventId::HarmonicTide);

        // Overdrive stacks cleanly up to 8h and decays in step()
        sim.activate_overdrive(7200.0);
        assert!((sim.overdrive_remaining_secs() - 7200.0).abs() < 1e-6);
        sim.step(0.1);
        assert!(sim.overdrive_remaining_secs() < 7200.0);
    }

    #[test]
    fn cosmic_fold_void_relics_challenges_and_astral_beacon() {
        let mut sim = Simulation::new();
        assert!(!sim.can_cosmic_fold());
        assert_eq!(sim.void_relics().len(), 4);
        assert_eq!(sim.challenges().len(), 6);
        assert_eq!(sim.astral_beacon_stage(), 0);

        // Reaching 1.5Mm unlocks Cosmic Fold and grants Void Prisms
        sim.orb.best_altitude = 1_500_000.0;
        sim.run_best_altitude = 1_500_000.0;
        assert!(sim.can_cosmic_fold());
        let prisms = sim.cosmic_fold();
        assert!(prisms >= 1);
        assert_eq!(sim.cosmic_fold_count(), 1);
        assert_eq!(sim.void_prisms(), prisms);

        // Give extra prisms to buy all 4 Void Relics
        sim.void_prisms += 20;
        assert!(sim.buy_void_relic(VoidRelicId::EchoOrb));
        assert_eq!(sim.echo_orb_level(), 1);
        assert!(sim.buy_void_relic(VoidRelicId::ChronoLab));
        assert!(sim.buy_void_relic(VoidRelicId::InfiniteStreak));
        assert!(sim.buy_void_relic(VoidRelicId::AstralHeadstart));
        assert!(!sim.buy_void_relic(VoidRelicId::AstralHeadstart)); // max level 1

        // ChronoLab halves research duration (CryoThrusters 300s -> 150s)
        seed_energy(&mut sim, 1000.0);
        let t0 = 1_800_000_000_u64;
        assert!(sim.start_research(ResearchId::CryoThrusters, t0));
        let done = sim.tick_clock(t0 + 150);
        assert_eq!(done.len(), 1);

        // AFK Ascent challenge disables manual taps & completes at 500m
        sim.start_challenge(ChallengeId::AfkAscent);
        assert_eq!(sim.active_challenge(), Some(ChallengeId::AfkAscent));
        assert!(!sim.tap().succeeded);
        sim.orb.altitude = 520.0;
        sim.orb.current_peak = 520.0;
        let out = sim.step(1.0 / 60.0);
        assert_eq!(out.challenges_completed.len(), 1);
        assert_eq!(out.challenges_completed[0].id, ChallengeId::AfkAscent);
        assert_eq!(sim.active_challenge(), None);
        assert_eq!(sim.completed_challenge_count(), 1);

        // SingleCharge locks max_charge to 1, and exit_challenge restores normal max_charge
        sim.start_challenge(ChallengeId::SingleCharge);
        assert_eq!(sim.orb().max_charge, 1);
        sim.exit_challenge();
        assert!(sim.orb().max_charge >= BASE_MAX_CHARGE);

        // OrbitalTrial applies 1.5x upgrade cost multiplier
        let normal_cost = sim.upgrades()[0].cost;
        sim.start_challenge(ChallengeId::OrbitalTrial);
        let trial_cost = sim.upgrades()[0].cost;
        assert!((trial_cost / normal_cost - 1.5).abs() < 1e-4);
        sim.exit_challenge();

        // 5-Stage Astral Beacon builds Stages 1..4 by energy, Stage 5 requires 10Gm
        seed_energy(&mut sim, 1e35);
        for _ in 0..4 {
            assert!(sim.build_astral_beacon_stage());
        }
        assert_eq!(sim.astral_beacon_stage(), 4);
        assert!(!sim.build_astral_beacon_stage()); // Needs 10Gm altitude for Stage 5
        sim.orb.best_altitude = ASTRAL_BEACON_FINAL_ALTITUDE;
        assert!(sim.build_astral_beacon_stage());
        assert!(sim.astral_beacon_complete());

        // Save/load preserves all Milestone 7 state
        let json = sim.to_save_json_at(t0 + 500).expect("save m7");
        let restored = Simulation::from_save_json(&json).expect("load m7");
        assert_eq!(restored.cosmic_fold_count(), 1);
        assert_eq!(restored.echo_orb_level(), 1);
        assert_eq!(restored.completed_challenge_count(), 1);
        assert_eq!(restored.astral_beacon_stage(), ASTRAL_BEACON_MAX_STAGE);
    }
}
