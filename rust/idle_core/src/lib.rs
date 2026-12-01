//! Pure-Rust simulation engine for Cosmic Pulse (zero Godot dependencies).

pub mod bounties;
pub mod constellations;
pub mod cosmetics;
pub mod economy;
pub mod endgame;
pub mod format;
pub mod physics;
pub mod research;
pub mod save;

pub use bounties::{
    ACTIVE_BOUNTY_SLOTS, ActiveBounty, BOUNTY_RNG_SEED, BountyClaimReport, BountyKind,
    BountyReadyEvent, BountyRollContext, BountyView, MAX_BOUNTY_MASTERY_STACKS,
    bounty_mastery_multiplier, snap_nice_altitude,
};
pub use constellations::{ConstellationId, ConstellationView};
pub use cosmetics::{CosmeticUnlockContext, OrbSkinId, OrbSkinView, TrailStyleId, TrailStyleView};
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
    AURORA_UPDRAFT_BANDS, ChamberMode, DESCENT_GRAVITY_MULTIPLIER, GRAVITY, GRAVITY_SCALE_EXPONENT,
    GRAVITY_SCALE_REF_ALTITUDE, LandingEvent, OrbState, PERFECT_PRE_IMPACT_BUFFER_SEC,
    PERFECT_RELEASE_GRACE_SEC, PeakEvent, PulseEvent, RingCollectEvent, SKY_RING_ALTITUDES,
    SkyRingView, StepOutput, TRAMPOLINE_CONTACT_DURATION, UpdraftEvent, ZoneUnlockEvent,
    arc_gravity_for_peak, is_prism_ring_index, launch_speed_for_peak_altitude,
    peak_altitude_for_launch_speed, updraft_band_at,
};
pub use research::{
    ActiveResearch, COMET_DURATION_SECS, COSMIC_EVENT_WINDOW_SECS, CometCollectEvent,
    CometRewardKind, CometState, CometView, CosmicEventId, DailyRewardReport, DailyStatusView,
    HARMONIC_SURGE_MULT, MAX_DAILY_MASTERY_STACKS, MAX_HARMONIC_SURGE_SECS, MAX_OVERDRIVE_SECS,
    OVERDRIVE_ENERGY_MULT, ResearchCompleteEvent, ResearchId, ResearchView, SECONDS_PER_DAY,
    daily_reward_preview, format_duration_secs,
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
const COMET_RNG_SEED: u64 = 0x5EED_C05A_1C01_u64;
const COMET_INITIAL_COOLDOWN_SECS: f64 = 38.0;

/// Pure-Rust simulation facade for the Cosmic Pulse unlimited-sky vertical bounce idle game.
#[derive(Debug, Clone)]
pub struct Simulation {
    chamber_mode: ChamberMode,
    energy: f64,
    total_energy: f64,
    run_total_energy: f64,
    total_bounces: u64,
    lifetime_bounces: u64,
    run_best_altitude: f64,
    fold_best_altitude: f64,
    starlight_shards: u64,
    prestige_count: u32,
    lifetime_prestiges: u32,
    upgrades: UpgradeState,
    prestige_upgrades: PrestigeUpgradeState,
    active_core: FlightCore,
    auto_buyer_enabled: bool,
    auto_buyer_cooldown: f64,
    orb: OrbState,
    eps: RollingEps,
    arc_elapsed_secs: f64,
    last_arc_eps: f64,
    arc_gravity: f64,
    trampoline_contact: TrampolineContactState,
    perfect_grace_remaining: f32,
    buffered_perfect_remaining: f32,
    bounce_streak: u32,
    best_streak: u32,
    perfect_bounces_total: u64,
    total_rings_collected: u64,
    best_meteor_mult: f64,
    unlocked_milestones: HashSet<MilestoneId>,
    unlocked_constellations: HashSet<ConstellationId>,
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
    harmonic_surge_remaining_secs: f64,
    comet_rng_state: u64,
    comet_cooldown_secs: f64,
    comet_next_id: u64,
    active_comet: Option<CometState>,
    daily_streak: u32,
    last_daily_claim_day: u64,
    daily_mastery_stacks: u32,
    active_bounties: Vec<ActiveBounty>,
    bounties_completed_total: u64,
    bounty_rng_state: u64,
    bounty_next_id: u64,
    pending_bounties_ready: Vec<BountyReadyEvent>,
    active_orb_skin: OrbSkinId,
    active_trail_style: TrailStyleId,
    supporter_pack_owned: bool,
    last_clock_unix_secs: u64,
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
    entered_updrafts: [bool; AURORA_UPDRAFT_BANDS.len()],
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
        let mut sim = Self {
            chamber_mode: ChamberMode::SkyClimb,
            energy: 0.0,
            total_energy: 0.0,
            run_total_energy: 0.0,
            total_bounces: 0,
            lifetime_bounces: 0,
            run_best_altitude: 0.0,
            fold_best_altitude: 0.0,
            starlight_shards: 0,
            prestige_count: 0,
            lifetime_prestiges: 0,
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
            arc_elapsed_secs: 0.0,
            last_arc_eps: 0.0,
            arc_gravity: GRAVITY,
            trampoline_contact: TrampolineContactState::default(),
            perfect_grace_remaining: 0.0,
            buffered_perfect_remaining: 0.0,
            bounce_streak: 0,
            best_streak: 0,
            perfect_bounces_total: 0,
            total_rings_collected: 0,
            best_meteor_mult: 1.0,
            unlocked_milestones: HashSet::new(),
            unlocked_constellations: HashSet::new(),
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
            harmonic_surge_remaining_secs: 0.0,
            comet_rng_state: COMET_RNG_SEED,
            comet_cooldown_secs: COMET_INITIAL_COOLDOWN_SECS,
            comet_next_id: 1,
            active_comet: None,
            daily_streak: 0,
            last_daily_claim_day: 0,
            daily_mastery_stacks: 0,
            active_bounties: Vec::with_capacity(ACTIVE_BOUNTY_SLOTS),
            bounties_completed_total: 0,
            bounty_rng_state: BOUNTY_RNG_SEED,
            bounty_next_id: 1,
            pending_bounties_ready: Vec::new(),
            active_orb_skin: OrbSkinId::default(),
            active_trail_style: TrailStyleId::default(),
            supporter_pack_owned: false,
            last_clock_unix_secs: 0,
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
            entered_updrafts: [false; AURORA_UPDRAFT_BANDS.len()],
            peak_meteor_intensity: 0.0,
            highest_zone_index: 0,
            auto_pulse_cooldown: 0.0,
            last_saved_unix_secs: 0,
            last_eps_snapshot: 0.0,
        };
        sim.ensure_active_bounties();
        sim
    }

    /// Advances physics, auto-thruster pulses, orbital drones, sky rings, Starlight Comets,
    /// trampoline spring, Stage-1/2/3 burns, Capacitor slingshots, milestones, auto-buyer, and EPS.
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
        if self.harmonic_surge_remaining_secs > 0.0 {
            self.harmonic_surge_remaining_secs =
                (self.harmonic_surge_remaining_secs - dt as f64).max(0.0);
        }
        self.buffered_perfect_remaining = (self.buffered_perfect_remaining - dt).max(0.0);

        if self.orb.altitude > 0.0
            || self.orb.velocity_y > 0.0
            || self.trampoline_contact.is_active()
        {
            self.arc_elapsed_secs += dt as f64;
        }

        // Starlight Comet lifecycle (only counts down while actively playing so resting state stays idle)
        let mut auto_collected_comets = Vec::new();
        if let Some(mut comet) = self.active_comet {
            comet.elapsed += dt;
            if comet.elapsed >= comet.duration {
                self.active_comet = None;
                self.comet_cooldown_secs = self.roll_comet_cooldown();
            } else {
                self.active_comet = Some(comet);
                if self.has_constellation(ConstellationId::Cygnus)
                    && comet.progress() >= 0.75
                    && let Some(ev) = self.collect_comet()
                {
                    auto_collected_comets.push(ev);
                }
            }
        } else if self.total_bounces > 0
            || self.orb.altitude > 0.0
            || self.effective_auto_pulse_level() >= 1
        {
            self.comet_cooldown_secs -= dt as f64;
            if self.comet_cooldown_secs <= 0.0 {
                self.spawn_comet();
            }
        }

        let mut auto_pulses = Vec::new();
        let eff_auto_pulse = self.effective_auto_pulse_level();
        if eff_auto_pulse >= 1 {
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
                self.auto_pulse_cooldown = UpgradeState::auto_pulse_interval_for_level(
                    eff_auto_pulse,
                    self.prestige_upgrades.hyper_core,
                );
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
        let eff_trampoline = self.effective_trampoline_level();
        let gravity_mult = self
            .active_challenge
            .map_or(1.0, ChallengeId::gravity_multiplier);
        let params = SkyClimbParams {
            trampoline_level: eff_trampoline,
            trampoline_retention: UpgradeState::trampoline_retention_for_level(eff_trampoline),
            trampoline_multiplier: UpgradeState::trampoline_multiplier_for_level(eff_trampoline),
            impact_base_value: self.upgrades.impact_base_value(),
            booster_rocket_level: self.effective_booster_rocket_level(),
            rocket_accel: self.upgrades.rocket_accel(warp_mult, self.active_core),
            rocket_burn_duration: self.upgrades.rocket_burn_duration() as f32,
            stage_two_level: self.effective_stage_two_level(),
            stage_two_accel: self
                .upgrades
                .stage_two_accel(warp_mult * warp_stage_mult, self.active_core),
            stage_two_burn_duration: self.upgrades.stage_two_burn_duration() as f32,
            kinetic_capacitor_boost: (self.upgrades.kinetic_capacitor_boost() * cap_research_mult)
                .min(0.85),
            stage_three_level: self.effective_stage_three_level(),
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
            updraft_lift_frac: if self.has_constellation(ConstellationId::Vela) {
                0.56
            } else {
                0.28
            },
            updraft_energy_mult: if self.has_constellation(ConstellationId::Vela) {
                2.0
            } else {
                1.0
            },
            draco_meteor_nova: self.has_constellation(ConstellationId::Draco),
            orion_prism_chain: self.has_constellation(ConstellationId::Orion),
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
                    entered_updrafts: &mut self.entered_updrafts,
                    trampoline_flex: &mut self.trampoline_flex,
                    trampoline_flex_vel: &mut self.trampoline_flex_vel,
                    peak_meteor_intensity: &mut self.peak_meteor_intensity,
                    highest_zone_index: &mut self.highest_zone_index,
                },
            ),
        };

        self.run_best_altitude = self.run_best_altitude.max(self.orb.current_peak);
        if self.orb.current_peak > 0.0 {
            self.advance_bounties_max(BountyKind::ReachAltitude, self.orb.current_peak);
        }
        for peak in &phys.peaks {
            self.run_best_altitude = self.run_best_altitude.max(peak.altitude);
            self.advance_bounties_max(BountyKind::ReachAltitude, peak.altitude);
        }

        for ring in &phys.rings {
            self.total_rings_collected = self.total_rings_collected.saturating_add(1);
            self.add_energy(ring.energy_gained);
            self.advance_bounties_add(BountyKind::CollectRings, 1.0);
        }

        for updraft in &phys.updrafts {
            self.add_energy(updraft.energy_gained);
        }

        for landing in &phys.landings {
            self.run_best_altitude = self.run_best_altitude.max(landing.peak_altitude);
            self.best_meteor_mult = self.best_meteor_mult.max(landing.meteor_multiplier);
            self.add_energy(landing.energy_gained);
            self.total_bounces = self.total_bounces.saturating_add(1);
            self.lifetime_bounces = self.lifetime_bounces.saturating_add(1);
            self.last_arc_eps = landing.energy_gained / self.arc_elapsed_secs.max(1.5);
            self.arc_elapsed_secs = 0.0;
            self.advance_bounties_add(BountyKind::LandBounces, 1.0);
            self.advance_bounties_max(BountyKind::ReachAltitude, landing.peak_altitude);
            if landing.meteor_multiplier >= 1.4 {
                self.advance_bounties_add(BountyKind::MeteorSlams, 1.0);
            }
        }
        self.fold_best_altitude = self.fold_best_altitude.max(self.run_best_altitude);

        if !self.trampoline_contact.is_active()
            && self.orb.altitude <= 0.0
            && self.orb.velocity_y <= 0.0
            && self.orb.rocket_burn_remaining <= 0.0
        {
            self.arc_elapsed_secs = 0.0;
        }

        let mut triggered_pulses = Vec::new();
        if self.buffered_perfect_remaining > 0.0
            && (self.trampoline_contact.is_active() || self.perfect_grace_remaining > 0.0)
            && self.orb.charge >= 1.0
        {
            self.buffered_perfect_remaining = 0.0;
            triggered_pulses.push(self.fire_pulse(false));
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
                    .filter(|&id| {
                        !self.is_upgrade_disabled_by_challenge(id)
                            && self.upgrades.can_afford(id, eff_energy)
                    })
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
        let bounties_ready = std::mem::take(&mut self.pending_bounties_ready);

        StepOutput {
            landings: phys.landings,
            peaks: phys.peaks,
            auto_pulses,
            triggered_pulses,
            zone_unlocks: phys.zone_unlocks,
            rings: phys.rings,
            updrafts: phys.updrafts,
            auto_collected_comets,
            milestones,
            challenges_completed,
            bounties_ready,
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

    /// Returns whether run upgrade `id` is disabled by the currently active Cosmic Challenge.
    pub fn is_upgrade_disabled_by_challenge(&self, id: UpgradeId) -> bool {
        match self.active_challenge {
            Some(ChallengeId::FreefallSprint) => id == UpgradeId::Trampoline,
            Some(ChallengeId::PureElastic) => matches!(
                id,
                UpgradeId::BoosterRocket | UpgradeId::StageTwoBooster | UpgradeId::StageThreeWarp
            ),
            Some(ChallengeId::SingleCharge) => id == UpgradeId::PulseCharge,
            _ => false,
        }
    }

    /// Effective Trampoline level taking active Cosmic Challenge rules into account.
    pub fn effective_trampoline_level(&self) -> u32 {
        match self.active_challenge {
            Some(ChallengeId::FreefallSprint) => 0,
            Some(ChallengeId::AfkAscent) => self.upgrades.trampoline.max(1),
            _ => self.upgrades.trampoline,
        }
    }

    /// Effective Auto-Thruster level taking active Cosmic Challenge rules into account.
    pub fn effective_auto_pulse_level(&self) -> u32 {
        match self.active_challenge {
            Some(ChallengeId::AfkAscent) => self.upgrades.auto_pulse.max(1),
            _ => self.upgrades.auto_pulse,
        }
    }

    /// Effective Booster Rocket level taking active Cosmic Challenge rules into account.
    pub fn effective_booster_rocket_level(&self) -> u32 {
        if self.active_challenge == Some(ChallengeId::PureElastic) {
            0
        } else {
            self.upgrades.booster_rocket
        }
    }

    /// Effective Stage-2 Ignition level taking active Cosmic Challenge rules into account.
    pub fn effective_stage_two_level(&self) -> u32 {
        if self.active_challenge == Some(ChallengeId::PureElastic) {
            0
        } else {
            self.upgrades.stage_two_booster
        }
    }

    /// Effective Stage-3 Warp Core level taking active Cosmic Challenge rules into account.
    pub fn effective_stage_three_level(&self) -> u32 {
        if self.active_challenge == Some(ChallengeId::PureElastic) {
            0
        } else {
            self.upgrades.stage_three_warp
        }
    }

    /// Returns whether tapping right now will score a Perfect Bounce on the trampoline.
    pub fn trampoline_perfect_window(&self) -> bool {
        self.effective_trampoline_level() >= 1
            && (self.trampoline_contact.is_active() || self.perfect_grace_remaining > 0.0)
    }

    /// Exact closed-form time (seconds) until the falling orb impacts the trampoline (`-1.0` if not falling onto trampoline).
    pub fn impact_eta_secs(&self) -> f32 {
        if self.trampoline_contact.is_active() {
            return 0.0;
        }
        if self.effective_trampoline_level() >= 1
            && self.orb.altitude > 0.0
            && self.orb.velocity_y < 0.0
        {
            let v_down = -self.orb.velocity_y;
            let gravity_mult = self
                .active_challenge
                .map_or(1.0, ChallengeId::gravity_multiplier)
                .max(1.0);
            let g = self.arc_gravity.max(GRAVITY) * gravity_mult * DESCENT_GRAVITY_MULTIPLIER;
            let disc = (v_down * v_down + 2.0 * g * self.orb.altitude).max(0.0);
            ((-v_down + disc.sqrt()) / g) as f32
        } else {
            -1.0
        }
    }

    fn effective_max_charge(&self) -> u32 {
        if self.active_challenge == Some(ChallengeId::SingleCharge) {
            1
        } else {
            self.upgrades
                .max_charge(self.prestige_upgrades.hyper_core, self.active_core)
        }
    }

    /// Spends 1 Charge to boost the orb upward (or buffers a Perfect Bounce right before trampoline impact).
    pub fn tap(&mut self) -> PulseEvent {
        if self.active_challenge == Some(ChallengeId::AfkAscent) {
            return PulseEvent {
                altitude: self.orb.altitude,
                energy_gained: 0.0,
                is_auto: false,
                is_perfect: false,
                charge_remaining: self.orb.charge,
                succeeded: false,
            };
        }
        let eta = self.impact_eta_secs();
        if (0.0..=PERFECT_PRE_IMPACT_BUFFER_SEC).contains(&eta)
            && !self.trampoline_contact.is_active()
            && self.orb.altitude > 0.0
        {
            self.buffered_perfect_remaining = 0.14;
            return PulseEvent {
                altitude: self.orb.altitude,
                energy_gained: 0.0,
                is_auto: false,
                is_perfect: false,
                charge_remaining: self.orb.charge,
                succeeded: true,
            };
        }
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

    fn next_comet_u64(&mut self) -> u64 {
        self.comet_rng_state = self
            .comet_rng_state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.comet_rng_state
    }

    fn roll_comet_cooldown(&mut self) -> f64 {
        COMET_INITIAL_COOLDOWN_SECS + (self.next_comet_u64() % 18) as f64
    }

    fn spawn_comet(&mut self) {
        let r_kind = (self.next_comet_u64() >> 16) % 100;
        let reward = if r_kind < 60 {
            CometRewardKind::StarlightCache
        } else if r_kind < 85 {
            CometRewardKind::HarmonicSurge
        } else {
            CometRewardKind::ChronoSpark
        };
        let r_y = ((self.next_comet_u64() >> 16) % 1000) as f32 / 1000.0;
        let y_frac = 0.18 + r_y * 0.28;
        let left_to_right = ((self.next_comet_u64() >> 16) & 1) == 0;
        let id = self.comet_next_id;
        self.comet_next_id = self.comet_next_id.saturating_add(1);
        self.active_comet = Some(CometState {
            id,
            reward,
            elapsed: 0.0,
            duration: COMET_DURATION_SECS,
            y_frac,
            left_to_right,
        });
    }

    /// Returns the currently gliding Starlight Comet, if one is active.
    pub fn active_comet(&self) -> Option<CometView> {
        self.active_comet.map(CometState::view)
    }

    /// Remaining seconds of `2.0x` Harmonic Surge energy boost from Starlight Comets.
    pub fn harmonic_surge_remaining_secs(&self) -> f64 {
        self.harmonic_surge_remaining_secs
    }

    /// Collects the active Starlight Comet (if present) and awards its reward.
    pub fn collect_comet(&mut self) -> Option<CometCollectEvent> {
        let comet = self.active_comet.take()?;
        self.comet_cooldown_secs = self.roll_comet_cooldown();
        self.advance_bounties_add(BountyKind::CatchComets, 1.0);

        let cache_burst = |sim: &Simulation, secs: f64| -> f64 {
            let eps_based = sim.energy_per_sec().max(sim.drone_eps()) * secs;
            let floor_based = sim.upgrades.impact_base_value()
                * 18.0
                * sky_zone_for_altitude(sim.orb.best_altitude).multiplier
                * sim.global_energy_multiplier();
            eps_based.max(floor_based)
        };

        match comet.reward {
            CometRewardKind::StarlightCache => {
                let gained = cache_burst(self, 45.0);
                self.add_energy(gained);
                Some(CometCollectEvent {
                    reward: CometRewardKind::StarlightCache,
                    energy_gained: gained,
                    surge_secs_added: 0.0,
                    research_secs_reduced: 0,
                    label: format!("★ COMET +{} ⚡", format_number(gained)),
                })
            }
            CometRewardKind::HarmonicSurge => {
                let added = 45.0;
                self.harmonic_surge_remaining_secs =
                    (self.harmonic_surge_remaining_secs + added).min(MAX_HARMONIC_SURGE_SECS);
                Some(CometCollectEvent {
                    reward: CometRewardKind::HarmonicSurge,
                    energy_gained: 0.0,
                    surge_secs_added: added,
                    research_secs_reduced: 0,
                    label: "★ SURGE 2× (45s)".to_string(),
                })
            }
            CometRewardKind::ChronoSpark => {
                if !self.active_research.is_empty() {
                    let reduced: u64 = 900;
                    for act in &mut self.active_research {
                        act.duration_secs = act.duration_secs.saturating_sub(reduced);
                    }
                    Some(CometCollectEvent {
                        reward: CometRewardKind::ChronoSpark,
                        energy_gained: 0.0,
                        surge_secs_added: 0.0,
                        research_secs_reduced: reduced,
                        label: "★ LAB -15m!".to_string(),
                    })
                } else {
                    let gained = cache_burst(self, 75.0);
                    self.add_energy(gained);
                    Some(CometCollectEvent {
                        reward: CometRewardKind::StarlightCache,
                        energy_gained: gained,
                        surge_secs_added: 0.0,
                        research_secs_reduced: 0,
                        label: format!("★ COMET +{} ⚡", format_number(gained)),
                    })
                }
            }
        }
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

        let mut lyra_echo = false;
        if is_perfect {
            self.perfect_bounces_total = self.perfect_bounces_total.saturating_add(1);
            self.bounce_streak = self.bounce_streak.saturating_add(1);
            self.best_streak = self.best_streak.max(self.bounce_streak);
            self.advance_bounties_add(BountyKind::PerfectBounces, 1.0);
            if self.has_constellation(ConstellationId::Lyra)
                && self.perfect_bounces_total.is_multiple_of(3)
            {
                lyra_echo = true;
            }
        }

        self.orb.charge = (self.orb.charge - 1.0).max(0.0);
        if lyra_echo {
            self.orb.charge = (self.orb.charge + 1.0).min(self.orb.max_charge as f64);
        }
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

        if self.effective_booster_rocket_level() >= 1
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
            let lyra_mult = if lyra_echo { 1.40 } else { 1.0 };
            2.0 * self.active_core.perfect_energy_mult() * self.harmonic_research_mult() * lyra_mult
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
        if self.is_upgrade_disabled_by_challenge(id) {
            return 0;
        }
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
            let constellation_mult = if self.has_constellation(ConstellationId::Cassiopeia) {
                1.25
            } else {
                1.0
            };
            (((self.run_best_altitude / 1_250.0).powf(0.58)
                * (1.0 + (self.run_total_energy.max(1.0).log10() / 7.5)))
                * research_mult
                * constellation_mult)
                .floor()
                .max(1.0) as u64
        }
    }

    fn reset_arc_runtime_state(&mut self) {
        self.eps = RollingEps::default();
        self.arc_elapsed_secs = 0.0;
        self.last_arc_eps = 0.0;
        self.arc_gravity = GRAVITY;
        self.trampoline_contact = TrampolineContactState::default();
        self.perfect_grace_remaining = 0.0;
        self.buffered_perfect_remaining = 0.0;
        self.bounce_streak = 0;
        self.trampoline_flex = 0.0;
        self.trampoline_flex_vel = 0.0;
        self.peak_emitted_this_arc = false;
        self.arc_beat_record = false;
        self.stage_two_fired_this_arc = false;
        self.stage_three_fired_this_arc = false;
        self.collected_rings.fill(false);
        self.rings_collected_this_arc = 0;
        self.entered_updrafts.fill(false);
        self.peak_meteor_intensity = 0.0;
        self.auto_pulse_cooldown = 0.0;
        self.auto_buyer_cooldown = 0.0;
    }

    /// Performs a Horizon Shift prestige, awarding Starlight Shards and resetting run progress.
    pub fn prestige(&mut self) -> u64 {
        if !self.can_prestige() {
            return 0;
        }
        let shards = self.pending_prestige_shards();
        self.starlight_shards = self.starlight_shards.saturating_add(shards);
        self.prestige_count = self.prestige_count.saturating_add(1);
        self.lifetime_prestiges = self.lifetime_prestiges.saturating_add(1);

        self.energy = 0.0;
        self.run_total_energy = 0.0;
        self.total_bounces = 0;
        self.run_best_altitude = 0.0;
        self.upgrades = UpgradeState::default();
        self.reset_arc_runtime_state();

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

        let trampoline_ok = self.active_challenge != Some(ChallengeId::FreefallSprint);
        let rockets_ok = self.active_challenge != Some(ChallengeId::PureElastic);
        if (self.prestige_upgrades.meteor_mastery >= 1 || self.void_relics.astral_headstart >= 1)
            && trampoline_ok
        {
            self.upgrades.trampoline = 1;
        }
        if self.void_relics.astral_headstart >= 1 {
            self.upgrades.auto_pulse = 1;
            if rockets_ok {
                self.upgrades.booster_rocket = 1;
            }
        }
        self.orb.max_charge = self.effective_max_charge();
        self.orb.charge = self.orb.max_charge as f64;

        self.evaluate_milestones();

        shards
    }

    /// Highest altitude reached in the current Cosmic Fold cycle (persists across Horizon Shifts).
    pub fn fold_best_altitude(&self) -> f64 {
        self.fold_best_altitude.max(self.run_best_altitude)
    }

    /// Returns whether the player has reached `1Mm` in this Cosmic Fold cycle for a 2nd-layer prestige.
    pub fn can_cosmic_fold(&self) -> bool {
        self.fold_best_altitude() >= COSMIC_FOLD_MIN_ALTITUDE
    }

    /// Void Prisms that would be awarded by performing a Cosmic Fold right now.
    pub fn pending_void_prisms(&self) -> u64 {
        let best = self.fold_best_altitude();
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
        self.fold_best_altitude = 0.0;
        self.starlight_shards = 0;
        self.prestige_count = 0;
        self.upgrades = UpgradeState::default();
        self.prestige_upgrades = PrestigeUpgradeState::default();
        self.auto_buyer_enabled = false;
        self.active_challenge = None;
        self.reset_arc_runtime_state();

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

    pub fn affordable_void_relic_count(&self) -> u32 {
        VoidRelicId::ALL
            .iter()
            .filter(|&&id| self.void_relics.can_afford(id, self.void_prisms))
            .count() as u32
    }

    pub fn buy_void_relic(&mut self, id: VoidRelicId) -> bool {
        if !self.void_relics.can_afford(id, self.void_prisms) {
            return false;
        }
        let cost = self.void_relics.cost_prisms(id);
        self.void_prisms -= cost;
        self.void_relics.increment(id);
        if id == VoidRelicId::AstralHeadstart {
            if self.active_challenge != Some(ChallengeId::FreefallSprint) {
                self.upgrades.trampoline = self.upgrades.trampoline.max(1);
            }
            self.upgrades.auto_pulse = self.upgrades.auto_pulse.max(1);
            if self.active_challenge != Some(ChallengeId::PureElastic) {
                self.upgrades.booster_rocket = self.upgrades.booster_rocket.max(1);
            }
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
        self.reset_arc_runtime_state();
        if (self.prestige_upgrades.meteor_mastery >= 1 || self.void_relics.astral_headstart >= 1)
            && id != ChallengeId::FreefallSprint
        {
            self.upgrades.trampoline = 1;
        }
        if self.void_relics.astral_headstart >= 1 {
            self.upgrades.auto_pulse = 1;
            if id != ChallengeId::PureElastic {
                self.upgrades.booster_rocket = 1;
            }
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
                if old_level == 0
                    && self.upgrades.trampoline == 0
                    && self.active_challenge != Some(ChallengeId::FreefallSprint)
                {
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

    /// Returns whether Starlight Constellation `id` is permanently unlocked.
    pub fn has_constellation(&self, id: ConstellationId) -> bool {
        self.unlocked_constellations.contains(&id)
    }

    pub fn unlocked_constellation_count(&self) -> usize {
        self.unlocked_constellations.len()
    }

    /// Number of locked Starlight Constellations currently affordable with Starlight Shards.
    pub fn affordable_constellation_count(&self) -> u32 {
        ConstellationId::ALL
            .iter()
            .filter(|&&id| {
                !self.unlocked_constellations.contains(&id)
                    && self.starlight_shards >= id.cost_shards()
            })
            .count() as u32
    }

    /// Returns UI snapshots for all 6 permanent Starlight Constellations.
    pub fn constellations(&self) -> Vec<ConstellationView> {
        ConstellationId::ALL
            .iter()
            .map(|&id| {
                ConstellationView::build(
                    id,
                    self.unlocked_constellations.contains(&id),
                    self.starlight_shards,
                )
            })
            .collect()
    }

    /// Permanently unlocks a Starlight Constellation with Starlight Shards (persists across Folds!).
    pub fn buy_constellation(&mut self, id: ConstellationId) -> bool {
        if self.unlocked_constellations.contains(&id) || self.starlight_shards < id.cost_shards() {
            return false;
        }
        self.starlight_shards -= id.cost_shards();
        self.unlocked_constellations.insert(id);
        true
    }

    fn cassiopeia_drone_mult(&self) -> f64 {
        if self.has_constellation(ConstellationId::Cassiopeia) {
            1.25
        } else {
            1.0
        }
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
                MilestoneId::FirstShift => self.lifetime_prestiges.max(self.prestige_count) >= 1,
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
                    MilestoneId::FirstShift => {
                        let shifts = self.lifetime_prestiges.max(self.prestige_count);
                        (shifts as f64, 1.0, format!("{} / 1", shifts.min(1)))
                    }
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

        let eff_tramp = self.effective_trampoline_level();
        let eff_auto = self.effective_auto_pulse_level();
        let has_automation = (eff_tramp >= 1 && eff_auto >= 1) || self.upgrades.orbital_drones >= 1;
        let raw_elapsed = now_unix_secs.saturating_sub(self.last_saved_unix_secs);
        self.last_saved_unix_secs = now_unix_secs;

        if !has_automation || raw_elapsed < OFFLINE_MIN_SECS {
            return OfflineReport::default();
        }

        let offline_cap = if self.supporter_pack_owned {
            24 * 3600
        } else if self.has_research(ResearchId::OfflineVault) {
            OFFLINE_MAX_SECS + 4 * 3600
        } else {
            OFFLINE_MAX_SECS
        };
        let capped_secs = raw_elapsed.min(offline_cap);
        let capped_f = capped_secs as f64;
        let od_frac = if capped_f > 0.0 {
            (self.overdrive_remaining_secs.min(capped_f) / capped_f).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let od_mult = 1.0 + (OVERDRIVE_ENERGY_MULT - 1.0) * od_frac;
        let snap_od_scale = if self.overdrive_remaining_secs > 0.0 {
            od_mult / OVERDRIVE_ENERGY_MULT
        } else {
            1.0
        };
        let offline_research_mult = if self.has_research(ResearchId::OfflineVault) {
            1.25
        } else {
            1.0
        };
        let supporter_offline_mult = if self.supporter_pack_owned { 2.0 } else { 1.0 };
        let zone_mult = sky_zone_for_altitude(self.orb.best_altitude).multiplier;
        let perm_global = self.permanent_global_energy_multiplier_without_overdrive() * od_mult;
        let base_drone_eps = self
            .upgrades
            .drone_base_eps(self.run_best_altitude.max(10.0) * 0.45, self.active_core)
            * self.drone_research_mult()
            * self.cassiopeia_drone_mult()
            * zone_mult
            * perm_global
            * self.prestige_upgrades.starlight_yield_mult()
            * self.milestone_energy_multiplier();
        let auto_baseline_eps = if eff_tramp >= 1 && eff_auto >= 1 {
            let ref_peak = self.run_best_altitude.max(12.0);
            let peak_factor = (ref_peak / 3.5).max(0.35).powf(0.90);
            (self.upgrades.impact_base_value()
                * peak_factor
                * UpgradeState::trampoline_multiplier_for_level(eff_tramp)
                * zone_mult
                * perm_global
                * self.prestige_upgrades.starlight_yield_mult()
                * self.milestone_energy_multiplier())
                / 7.0
        } else {
            0.0
        };

        let offline_rate = ((self.last_eps_snapshot * 0.55 * snap_od_scale)
            .max(base_drone_eps + auto_baseline_eps))
            * self.active_core.offline_mult()
            * offline_research_mult
            * supporter_offline_mult;
        let gained = offline_rate * (capped_secs as f64);
        if !gained.is_finite() || gained <= 0.0 {
            return OfflineReport::default();
        }

        // Advance Overdrive & transient Harmonic Surge timers while offline too
        if self.overdrive_remaining_secs > 0.0 {
            self.overdrive_remaining_secs =
                (self.overdrive_remaining_secs - capped_secs as f64).max(0.0);
        }
        if self.harmonic_surge_remaining_secs > 0.0 {
            self.harmonic_surge_remaining_secs =
                (self.harmonic_surge_remaining_secs - capped_secs as f64).max(0.0);
        }

        self.energy += gained;
        self.total_energy += gained;
        self.run_total_energy += gained;
        self.last_eps_snapshot = offline_rate / supporter_offline_mult;
        // Supporter Pack already applies ad-free 2x offline automatically
        self.last_offline_energy_gained = if self.supporter_pack_owned {
            0.0
        } else {
            gained
        };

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
            self.last_clock_unix_secs = self.last_clock_unix_secs.max(now_unix_secs);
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
        1 + usize::from(self.has_research(ResearchId::LabMultiplexer))
            + usize::from(self.supporter_pack_owned)
    }

    pub fn active_research_count(&self) -> usize {
        self.active_research.len()
    }

    pub fn completed_research_count(&self) -> usize {
        self.completed_research.len()
    }

    pub fn affordable_research_count(&self) -> u32 {
        if self.active_research.len() >= self.max_research_slots() || !self.energy.is_finite() {
            return 0;
        }
        ResearchId::ALL
            .iter()
            .filter(|&&id| {
                !self.completed_research.contains(&id)
                    && !self.active_research.iter().any(|a| a.id == id)
                    && self.energy >= id.cost_energy()
            })
            .count() as u32
    }

    /// Returns whether a Daily Resonance check-in reward can be claimed at `now_unix_secs`.
    pub fn can_claim_daily_reward(&self, now_unix_secs: u64) -> bool {
        now_unix_secs >= SECONDS_PER_DAY
            && (now_unix_secs / SECONDS_PER_DAY) > self.last_daily_claim_day
    }

    /// Convenience check against the last known wall-clock timestamp from `tick_clock()`.
    pub fn can_claim_daily_reward_at_clock(&self) -> bool {
        self.can_claim_daily_reward(self.last_clock_unix_secs)
    }

    pub fn daily_streak(&self) -> u32 {
        self.daily_streak
    }

    pub fn daily_mastery_stacks(&self) -> u32 {
        self.daily_mastery_stacks
    }

    /// Permanent Energy multiplier from completed 7-day Daily Resonance cycles (`1.00..=2.00`).
    pub fn daily_mastery_multiplier(&self) -> f64 {
        1.0 + 0.10 * (self.daily_mastery_stacks.min(MAX_DAILY_MASTERY_STACKS) as f64)
    }

    fn next_daily_day_for(&self, now_unix_secs: u64) -> u32 {
        let today = now_unix_secs / SECONDS_PER_DAY;
        if self.last_daily_claim_day > 0 && today <= self.last_daily_claim_day.saturating_add(2) {
            (self.daily_streak % 7) + 1
        } else {
            1
        }
    }

    /// Returns UI snapshot of the 7-day Daily Resonance check-in streak at `now_unix_secs`.
    pub fn daily_status(&self, now_unix_secs: u64) -> DailyStatusView {
        let can_claim = self.can_claim_daily_reward(now_unix_secs);
        let today = now_unix_secs / SECONDS_PER_DAY;
        let next_day = if can_claim {
            self.next_daily_day_for(now_unix_secs)
        } else {
            (self.daily_streak % 7) + 1
        };
        let seconds_until_next = if can_claim || now_unix_secs < SECONDS_PER_DAY {
            0
        } else {
            today
                .saturating_add(1)
                .saturating_mul(SECONDS_PER_DAY)
                .saturating_sub(now_unix_secs)
        };
        let stacks = self.daily_mastery_stacks.min(MAX_DAILY_MASTERY_STACKS);
        DailyStatusView {
            streak_day: self.daily_streak,
            next_day,
            can_claim,
            seconds_until_next,
            next_formatted: format_duration_secs(seconds_until_next),
            mastery_stacks: stacks,
            max_mastery_stacks: MAX_DAILY_MASTERY_STACKS,
            mastery_bonus_pct: stacks.saturating_mul(10),
            next_reward_preview: daily_reward_preview(next_day).to_string(),
        }
    }

    /// Claims today's Daily Resonance gift if available, advancing the forgiving 7-day streak.
    pub fn claim_daily_reward(&mut self, now_unix_secs: u64) -> DailyRewardReport {
        if now_unix_secs > 0 {
            self.last_clock_unix_secs = self.last_clock_unix_secs.max(now_unix_secs);
        }
        if !self.can_claim_daily_reward(now_unix_secs) {
            return DailyRewardReport::default();
        }
        let today = now_unix_secs / SECONDS_PER_DAY;
        let day = self.next_daily_day_for(now_unix_secs);
        self.last_daily_claim_day = today;

        let zone_mult = sky_zone_for_altitude(self.orb.best_altitude).multiplier;
        let base_eps = self
            .energy_per_sec()
            .max(self.drone_eps())
            .max(
                self.upgrades.impact_base_value()
                    * 1.2
                    * zone_mult
                    * self.permanent_global_energy_multiplier()
                    * self.prestige_upgrades.starlight_yield_mult()
                    * self.milestone_energy_multiplier(),
            )
            .max(0.15);

        let (energy_secs, floor_energy, overdrive_secs, shards_bonus): (f64, f64, f64, u64) =
            match day {
                1 => (20.0 * 60.0, 150.0, 3600.0, 0),
                2 => (30.0 * 60.0, 300.0, 5400.0, 0),
                3 => (45.0 * 60.0, 500.0, 7200.0, 2),
                4 => (60.0 * 60.0, 800.0, 7200.0, 0),
                5 => (90.0 * 60.0, 1_200.0, 10_800.0, 3),
                6 => (90.0 * 60.0, 1_600.0, 10_800.0, 4),
                _ => (120.0 * 60.0, 2_500.0, 14_400.0, 0),
            };

        let energy_gained = (base_eps * energy_secs).max(floor_energy);
        self.energy += energy_gained;
        self.total_energy += energy_gained;
        self.run_total_energy += energy_gained;
        self.activate_overdrive(overdrive_secs);
        if shards_bonus > 0 {
            self.starlight_shards = self.starlight_shards.saturating_add(shards_bonus);
        }

        if day >= 7 {
            self.daily_mastery_stacks = self
                .daily_mastery_stacks
                .saturating_add(1)
                .min(MAX_DAILY_MASTERY_STACKS);
            self.daily_streak = 0;
        } else {
            self.daily_streak = day;
        }

        let summary = if day >= 7 {
            format!(
                "DAY 7 GIFT: +{} ⚡ • +4h Overdrive • +10% Permanent Mastery!",
                format_number(energy_gained)
            )
        } else if shards_bonus > 0 {
            format!(
                "DAY {} GIFT: +{} ⚡ • +{} Overdrive • +{} ★ Shards",
                day,
                format_number(energy_gained),
                format_duration_secs(overdrive_secs as u64),
                shards_bonus
            )
        } else {
            format!(
                "DAY {} GIFT: +{} ⚡ • +{} Overdrive",
                day,
                format_number(energy_gained),
                format_duration_secs(overdrive_secs as u64)
            )
        };

        DailyRewardReport {
            claimed: true,
            day_number: day,
            energy_gained,
            overdrive_secs_added: overdrive_secs,
            shards_gained: shards_bonus,
            mastery_stacks_after: self.daily_mastery_stacks,
            summary,
        }
    }

    fn bounty_roll_context(&self) -> BountyRollContext {
        BountyRollContext {
            lifetime_bounces: self.lifetime_bounces.max(self.total_bounces),
            best_altitude: self.orb.best_altitude,
            run_best_altitude: self.run_best_altitude,
            trampoline_level: self.effective_trampoline_level(),
        }
    }

    fn ensure_active_bounties(&mut self) {
        let mut seen = HashSet::new();
        self.active_bounties.retain(|b| seen.insert(b.kind));
        while self.active_bounties.len() < ACTIVE_BOUNTY_SLOTS {
            let existing: Vec<BountyKind> = self.active_bounties.iter().map(|b| b.kind).collect();
            let ctx = self.bounty_roll_context();
            let b = bounties::roll_bounty(
                &mut self.bounty_rng_state,
                &mut self.bounty_next_id,
                ctx,
                &existing,
            );
            self.active_bounties.push(b);
        }
    }

    fn advance_bounties_add(&mut self, kind: BountyKind, delta: f64) {
        if !delta.is_finite() || delta <= 0.0 {
            return;
        }
        for (slot, b) in self.active_bounties.iter_mut().enumerate() {
            if b.kind != kind {
                continue;
            }
            let was_complete = b.is_complete();
            b.progress = (b.progress + delta).min(b.target);
            if !was_complete && b.is_complete() && !b.ready_notified {
                b.ready_notified = true;
                self.pending_bounties_ready.push(BountyReadyEvent {
                    slot,
                    title: b.title(),
                });
            }
        }
    }

    fn advance_bounties_max(&mut self, kind: BountyKind, value: f64) {
        if !value.is_finite() || value <= 0.0 {
            return;
        }
        for (slot, b) in self.active_bounties.iter_mut().enumerate() {
            if b.kind != kind {
                continue;
            }
            let was_complete = b.is_complete();
            if value > b.progress {
                b.progress = value.min(b.target);
            }
            if !was_complete && b.is_complete() && !b.ready_notified {
                b.ready_notified = true;
                self.pending_bounties_ready.push(BountyReadyEvent {
                    slot,
                    title: b.title(),
                });
            }
        }
    }

    fn bounty_reward_energy(&self, kind: BountyKind) -> f64 {
        let secs = kind.reward_secs();
        let eps_based = self.energy_per_sec().max(self.drone_eps()) * secs;
        let zone_mult = sky_zone_for_altitude(self.orb.best_altitude).multiplier;
        let tier_floor = self.upgrades.impact_base_value()
            * 22.0
            * zone_mult
            * self.permanent_global_energy_multiplier();
        eps_based.max(tier_floor)
    }

    /// Permanent Energy multiplier from completed Cosmic Bounties (`+5%` per 5 bounties, up to `2.0x`).
    pub fn bounty_mastery_multiplier(&self) -> f64 {
        bounty_mastery_multiplier(self.bounties_completed_total)
    }

    pub fn bounties_completed_total(&self) -> u64 {
        self.bounties_completed_total
    }

    pub fn claimable_bounty_count(&self) -> u32 {
        self.active_bounties
            .iter()
            .filter(|b| b.is_complete())
            .count() as u32
    }

    /// Returns read-only UI snapshots for all 3 active Cosmic Bounties.
    pub fn bounties(&self) -> Vec<BountyView> {
        self.active_bounties
            .iter()
            .enumerate()
            .map(|(slot, b)| b.view(slot, self.bounty_reward_energy(b.kind)))
            .collect()
    }

    /// Claims a completed Cosmic Bounty at `slot`, awarding Energy, every-3rd-bounty bonus,
    /// Bounty Mastery progress, and immediately rolling a fresh non-duplicate contract.
    pub fn claim_bounty(&mut self, slot: usize) -> BountyClaimReport {
        if slot >= self.active_bounties.len() || !self.active_bounties[slot].is_complete() {
            return BountyClaimReport::default();
        }
        let kind = self.active_bounties[slot].kind;
        let energy_gained = self.bounty_reward_energy(kind);
        self.energy += energy_gained;
        self.total_energy += energy_gained;
        self.run_total_energy += energy_gained;

        self.bounties_completed_total = self.bounties_completed_total.saturating_add(1);

        let mut bonus_research_secs = 0_u64;
        let mut bonus_overdrive_secs = 0.0_f64;
        if self.bounties_completed_total.is_multiple_of(3) {
            if !self.active_research.is_empty() {
                bonus_research_secs = 600;
                for act in &mut self.active_research {
                    act.duration_secs = act.duration_secs.saturating_sub(bonus_research_secs);
                }
            } else {
                bonus_overdrive_secs = 900.0;
                self.activate_overdrive(bonus_overdrive_secs);
            }
        }

        let other_kinds: Vec<BountyKind> = self
            .active_bounties
            .iter()
            .enumerate()
            .filter(|&(i, _)| i != slot)
            .map(|(_, b)| b.kind)
            .collect();
        let ctx = self.bounty_roll_context();
        let replacement = bounties::roll_bounty(
            &mut self.bounty_rng_state,
            &mut self.bounty_next_id,
            ctx,
            &other_kinds,
        );
        self.active_bounties[slot] = replacement;

        let summary = if bonus_research_secs > 0 {
            format!(
                "BOUNTY CLAIMED: +{} ⚡ • LAB -10m!",
                format_number(energy_gained)
            )
        } else if bonus_overdrive_secs > 0.0 {
            format!(
                "BOUNTY CLAIMED: +{} ⚡ • +15m OVERDRIVE!",
                format_number(energy_gained)
            )
        } else {
            format!("BOUNTY CLAIMED: +{} ⚡", format_number(energy_gained))
        };

        BountyClaimReport {
            claimed: true,
            slot,
            energy_gained,
            bonus_research_secs,
            bonus_overdrive_secs,
            bounties_completed_total: self.bounties_completed_total,
            summary,
        }
    }

    fn cosmetic_unlock_context(&self) -> CosmeticUnlockContext {
        CosmeticUnlockContext {
            best_altitude: self.orb.best_altitude,
            total_rings_collected: self.total_rings_collected,
            perfect_bounces_total: self.perfect_bounces_total,
            bounties_completed_total: self.bounties_completed_total,
            cosmic_fold_count: self.cosmic_fold_count,
            astral_beacon_stage: self.astral_beacon_stage,
            daily_mastery_stacks: self.daily_mastery_stacks,
            lifetime_bounces: self.lifetime_bounces.max(self.total_bounces),
            lifetime_prestiges: self.lifetime_prestiges.max(self.prestige_count),
            completed_challenge_count: self.completed_challenges.len(),
            supporter_pack_owned: self.supporter_pack_owned,
        }
    }

    pub fn active_orb_skin(&self) -> OrbSkinId {
        self.active_orb_skin
    }

    pub fn active_trail_style(&self) -> TrailStyleId {
        self.active_trail_style
    }

    pub fn orb_skins(&self) -> Vec<OrbSkinView> {
        let ctx = self.cosmetic_unlock_context();
        OrbSkinId::ALL
            .iter()
            .map(|&id| OrbSkinView {
                id,
                key: id.as_key(),
                name: id.name(),
                unlock_hint: id.unlock_hint(),
                unlocked: id.is_unlocked(ctx),
                equipped: self.active_orb_skin == id,
            })
            .collect()
    }

    pub fn trail_styles(&self) -> Vec<TrailStyleView> {
        let ctx = self.cosmetic_unlock_context();
        TrailStyleId::ALL
            .iter()
            .map(|&id| TrailStyleView {
                id,
                key: id.as_key(),
                name: id.name(),
                unlock_hint: id.unlock_hint(),
                unlocked: id.is_unlocked(ctx),
                equipped: self.active_trail_style == id,
            })
            .collect()
    }

    pub fn equip_orb_skin(&mut self, id: OrbSkinId) -> bool {
        if !id.is_unlocked(self.cosmetic_unlock_context()) {
            return false;
        }
        self.active_orb_skin = id;
        true
    }

    pub fn equip_trail_style(&mut self, id: TrailStyleId) -> bool {
        if !id.is_unlocked(self.cosmetic_unlock_context()) {
            return false;
        }
        self.active_trail_style = id;
        true
    }

    /// Whether the one-time Cosmic Supporter Pack entitlement is owned.
    pub fn supporter_pack_owned(&self) -> bool {
        self.supporter_pack_owned
    }

    /// Sets the Cosmic Supporter Pack entitlement (from native store purchase / restore).
    pub fn set_supporter_pack_owned(&mut self, owned: bool) {
        self.supporter_pack_owned = owned;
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

    fn permanent_global_energy_multiplier_without_overdrive(&self) -> f64 {
        self.current_cosmic_event.global_energy_mult()
            * self.void_relics.echo_orb_energy_mult()
            * self.challenge_energy_multiplier()
            * self.astral_beacon_multiplier()
            * self.daily_mastery_multiplier()
            * self.bounty_mastery_multiplier()
    }

    fn permanent_global_energy_multiplier(&self) -> f64 {
        let od = if self.overdrive_remaining_secs > 0.0 {
            OVERDRIVE_ENERGY_MULT
        } else {
            1.0
        };
        od * self.permanent_global_energy_multiplier_without_overdrive()
    }

    fn global_energy_multiplier(&self) -> f64 {
        let surge = if self.harmonic_surge_remaining_secs > 0.0 {
            HARMONIC_SURGE_MULT
        } else {
            1.0
        };
        self.permanent_global_energy_multiplier() * surge
    }

    /// Returns a clear, motivating "Next Goal" cliff guide string for the HUD.
    pub fn next_goal_text(&self) -> String {
        let cost_mult = self.upgrade_cost_multiplier();
        let unlock_order = [
            UpgradeId::Trampoline,
            UpgradeId::AutoPulse,
            UpgradeId::BoosterRocket,
            UpgradeId::OrbitalDrones,
            UpgradeId::StageTwoBooster,
            UpgradeId::KineticCapacitor,
        ];
        for id in unlock_order {
            if !self.is_upgrade_disabled_by_challenge(id) && self.upgrades.level(id) == 0 {
                return format!(
                    "NEXT CLIFF: {} ({} ⚡)",
                    id.name(),
                    format_number(self.upgrades.cost(id) * cost_mult)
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
        if !self.is_upgrade_disabled_by_challenge(UpgradeId::StageThreeWarp)
            && self.upgrades.level(UpgradeId::StageThreeWarp) == 0
        {
            return format!(
                "NEXT CLIFF: Stage-3 Warp Core ({} ⚡)",
                format_number(self.upgrades.cost(UpgradeId::StageThreeWarp) * cost_mult)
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
                format_altitude(self.fold_best_altitude())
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
            * self.cassiopeia_drone_mult()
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

    pub fn lifetime_bounces(&self) -> u64 {
        self.lifetime_bounces
    }

    pub fn energy_per_sec(&self) -> f64 {
        let rolling = self.eps.rate();
        if self.bounce_streak >= 1 || self.orb.altitude > 0.0 {
            rolling.max(self.drone_eps() + self.last_arc_eps * 0.85)
        } else {
            rolling
        }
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

    pub fn lifetime_prestiges(&self) -> u32 {
        self.lifetime_prestiges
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
            .filter(|&&id| {
                !self.is_upgrade_disabled_by_challenge(id)
                    && self.upgrades.can_afford(id, eff_energy)
            })
            .count() as u32
    }

    pub fn upgrades(&self) -> Vec<UpgradeView> {
        self.upgrades_for_bulk(BulkMode::One)
    }

    pub fn upgrades_for_bulk(&self, mode: BulkMode) -> Vec<UpgradeView> {
        let cost_mult = self.upgrade_cost_multiplier();
        let eff_energy = self.energy / cost_mult;
        let thrust_mult = self.prestige_upgrades.warp_thrust_mult()
            * self.research_thrust_mult()
            * self.current_cosmic_event.thrust_mult();
        let warp_stage_mult = if self.has_research(ResearchId::WarpCooling) {
            1.40
        } else {
            1.0
        };
        UpgradeId::ALL
            .iter()
            .map(|&id| {
                let mut v = self.upgrades.view(
                    id,
                    eff_energy,
                    self.prestige_upgrades,
                    self.active_core,
                    mode,
                    thrust_mult,
                    warp_stage_mult,
                );
                if !v.is_maxed && (cost_mult - 1.0).abs() > 1e-6 {
                    v.cost *= cost_mult;
                    v.cost_formatted = format_number(v.cost);
                }
                if self.is_upgrade_disabled_by_challenge(id) {
                    v.can_afford = false;
                    v.effect_label = "Disabled in Trial".to_string();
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

        let mut unlocked_const: Vec<String> = self
            .unlocked_constellations
            .iter()
            .map(|c| c.as_key().to_string())
            .collect();
        unlocked_const.sort();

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
            unlocked_constellations: unlocked_const,
            completed_research: completed_res,
            active_research: self.active_research.clone(),
            overdrive_remaining_secs: self.overdrive_remaining_secs,
            harmonic_surge_remaining_secs: self.harmonic_surge_remaining_secs,
            fold_best_altitude: self.fold_best_altitude.max(self.run_best_altitude),
            lifetime_bounces: self.lifetime_bounces.max(self.total_bounces),
            lifetime_prestiges: self.lifetime_prestiges.max(self.prestige_count),
            daily_streak: self.daily_streak,
            last_daily_claim_day: self.last_daily_claim_day,
            daily_mastery_stacks: self.daily_mastery_stacks,
            active_bounties: self.active_bounties.clone(),
            bounties_completed_total: self.bounties_completed_total,
            active_orb_skin: self.active_orb_skin,
            active_trail_style: self.active_trail_style,
            supporter_pack_owned: self.supporter_pack_owned,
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
        let unlocked_constellations: HashSet<ConstellationId> = data
            .unlocked_constellations
            .iter()
            .filter_map(|k| ConstellationId::from_key(k))
            .collect();
        let completed_research: HashSet<ResearchId> = data
            .completed_research
            .iter()
            .filter_map(|k| ResearchId::from_key(k))
            .collect();
        let mut seen_active_research = HashSet::new();
        let active_research: Vec<ActiveResearch> = data
            .active_research
            .into_iter()
            .filter(|a| !completed_research.contains(&a.id) && seen_active_research.insert(a.id))
            .collect();
        let completed_challenges: HashSet<ChallengeId> = data
            .completed_challenges
            .iter()
            .filter_map(|k| ChallengeId::from_key(k))
            .collect();

        let max_bounty_id = data.active_bounties.iter().map(|b| b.id).max().unwrap_or(0);
        let mut sim = Self {
            chamber_mode: data.chamber_mode,
            energy: data.energy,
            total_energy: data.total_energy,
            run_total_energy: data.run_total_energy,
            total_bounces: data.total_bounces,
            lifetime_bounces: data.lifetime_bounces,
            run_best_altitude: data.run_best_altitude,
            fold_best_altitude: data.fold_best_altitude,
            starlight_shards: data.starlight_shards,
            prestige_count: data.prestige_count,
            lifetime_prestiges: data.lifetime_prestiges,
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
                in_updraft: false,
            },
            eps: RollingEps::default(),
            arc_elapsed_secs: 0.0,
            last_arc_eps: 0.0,
            arc_gravity: GRAVITY,
            trampoline_contact: TrampolineContactState::default(),
            perfect_grace_remaining: 0.0,
            buffered_perfect_remaining: 0.0,
            bounce_streak: 0,
            best_streak: data.best_streak,
            perfect_bounces_total: data.perfect_bounces_total,
            total_rings_collected: data.total_rings_collected,
            best_meteor_mult: data.best_meteor_mult,
            unlocked_milestones,
            unlocked_constellations,
            completed_research,
            active_research,
            current_cosmic_event: CosmicEventId::SolarWind,
            cosmic_event_remaining_secs: COSMIC_EVENT_WINDOW_SECS,
            overdrive_remaining_secs: data.overdrive_remaining_secs,
            harmonic_surge_remaining_secs: data.harmonic_surge_remaining_secs,
            comet_rng_state: COMET_RNG_SEED,
            comet_cooldown_secs: COMET_INITIAL_COOLDOWN_SECS,
            comet_next_id: 1,
            active_comet: None,
            daily_streak: data.daily_streak,
            last_daily_claim_day: data.last_daily_claim_day,
            daily_mastery_stacks: data.daily_mastery_stacks,
            active_bounties: data.active_bounties,
            bounties_completed_total: data.bounties_completed_total,
            bounty_rng_state: BOUNTY_RNG_SEED
                .wrapping_add(data.bounties_completed_total.wrapping_mul(0x9E37_79B9)),
            bounty_next_id: max_bounty_id.saturating_add(1),
            pending_bounties_ready: Vec::new(),
            active_orb_skin: data.active_orb_skin,
            active_trail_style: data.active_trail_style,
            supporter_pack_owned: data.supporter_pack_owned,
            last_clock_unix_secs: data.last_saved_unix_secs,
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
            entered_updrafts: [false; AURORA_UPDRAFT_BANDS.len()],
            peak_meteor_intensity: 0.0,
            highest_zone_index,
            auto_pulse_cooldown: 0.0,
            last_saved_unix_secs: data.last_saved_unix_secs,
            last_eps_snapshot: data.last_eps_snapshot,
        };
        let cos_ctx = sim.cosmetic_unlock_context();
        if !sim.active_orb_skin.is_unlocked(cos_ctx) {
            sim.active_orb_skin = OrbSkinId::default();
        }
        if !sim.active_trail_style.is_unlocked(cos_ctx) {
            sim.active_trail_style = TrailStyleId::default();
        }
        sim.ensure_active_bounties();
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

    #[test]
    fn fold_best_altitude_anti_exploit_lifetime_stats_and_migration() {
        let mut sim = Simulation::new();
        sim.total_bounces = 15;
        sim.lifetime_bounces = 15;
        sim.orb.altitude = 1_600_000.0;
        sim.orb.current_peak = 1_600_000.0;
        sim.step(1.0 / 60.0);
        assert!(sim.fold_best_altitude() >= 1_600_000.0);
        assert!(sim.can_prestige());
        assert!(sim.can_cosmic_fold());

        // Horizon Shift preserves fold_best_altitude & increments lifetime_prestiges
        assert!(sim.prestige() >= 1);
        assert_eq!(sim.lifetime_prestiges(), 1);
        assert_eq!(sim.lifetime_bounces(), 15);
        assert!(
            sim.can_cosmic_fold(),
            "fold_best_altitude must survive Horizon Shift prestige"
        );

        // Cosmic Fold resets fold_best_altitude to 0.0 -> blocks immediate spam re-fold!
        let prisms = sim.cosmic_fold();
        assert!(prisms >= 1);
        assert_eq!(sim.fold_best_altitude(), 0.0);
        assert!(
            !sim.can_cosmic_fold(),
            "cosmic_fold() must reset fold_best_altitude so player cannot re-fold at 0m"
        );
        assert_eq!(sim.pending_void_prisms(), 0);
        assert_eq!(sim.lifetime_bounces(), 15);
        assert_eq!(sim.lifetime_prestiges(), 1);

        // Saving/loading right after Cosmic Fold keeps fold locked (fold_best_altitude == 0.0)
        let post_fold_json = sim.to_save_json_at(1_800_000_000).expect("save post fold");
        let post_fold_restored =
            Simulation::from_save_json(&post_fold_json).expect("load post fold");
        assert!(!post_fold_restored.can_cosmic_fold());
        assert_eq!(post_fold_restored.lifetime_bounces(), 15);
        assert_eq!(post_fold_restored.lifetime_prestiges(), 1);

        // Legacy save migration with cosmic_fold_count == 0 initializes fold_best_altitude from best_altitude
        let legacy_pre_fold = r#"{
            "version": 5,
            "chamber_mode": "SkyClimb",
            "energy": 100.0,
            "total_energy": 1000.0,
            "total_bounces": 42,
            "best_altitude": 1500000.0,
            "run_best_altitude": 200.0,
            "run_total_energy": 100.0,
            "trampoline": 1,
            "tap_thrust": 1,
            "pulse_charge": 0,
            "impact_value": 1,
            "auto_pulse": 0,
            "booster_rocket": 0,
            "starlight_shards": 5,
            "prestige_count": 3,
            "warp_thrust": 0,
            "starlight_yield": 0,
            "hyper_core": 0,
            "meteor_mastery": 0,
            "cosmic_fold_count": 0
        }"#;
        let mig = Simulation::from_save_json(legacy_pre_fold).expect("legacy migration");
        assert!(mig.can_cosmic_fold());
        assert_eq!(mig.lifetime_bounces(), 42);
        assert_eq!(mig.lifetime_prestiges(), 3);
    }

    #[test]
    fn si_altitude_formatting_gm_and_tm_consistency() {
        assert_eq!(format_altitude(1_000_000.0), "1.00Mm");
        assert_eq!(format_altitude(1_000_000_000.0), "1.00Gm");
        assert_eq!(format_altitude(10_000_000_000.0), "10.00Gm");
        assert_eq!(format_altitude(2_500_000_000_000.0), "2.50Tm");
    }

    #[test]
    fn steady_eps_and_offline_earnings_with_permanent_multipliers() {
        // Fresh resting state has 0.0 EPS
        let fresh = Simulation::new();
        assert_eq!(fresh.energy_per_sec(), 0.0);

        // Airborne chain keeps EPS steady via last_arc_eps even on long arcs
        let mut sim = Simulation::new();
        seed_energy(&mut sim, 10_000.0);
        assert!(sim.buy_upgrade(UpgradeId::Trampoline));
        assert!(sim.buy_upgrade(UpgradeId::TapThrust));
        for _ in 0..4 {
            assert!(sim.tap().succeeded);
        }
        let mut landed_once = false;
        for _ in 0..900 {
            let out = sim.step(1.0 / 60.0);
            if !out.landings.is_empty() {
                landed_once = true;
                break;
            }
        }
        assert!(landed_once);
        // Step into rebound flight so orb is airborne with bounce_streak >= 1
        for _ in 0..10 {
            sim.step(1.0 / 60.0);
        }
        assert!(sim.orb().altitude > 0.0);
        assert!(sim.energy_per_sec() > 0.0);

        // Compare offline earnings with permanent multipliers vs transient Harmonic Surge
        let mut base_sim = Simulation::new();
        seed_energy(&mut base_sim, 1_000_000.0);
        assert!(base_sim.buy_upgrade(UpgradeId::Trampoline));
        assert!(base_sim.buy_upgrade(UpgradeId::AutoPulse));
        assert!(base_sim.buy_upgrade(UpgradeId::OrbitalDrones));
        base_sim.run_best_altitude = 500.0;
        base_sim.orb.best_altitude = 500.0;
        base_sim.last_saved_unix_secs = 1_700_000_000;
        base_sim.last_eps_snapshot = 0.0;

        let mut boosted_sim = base_sim.clone();
        boosted_sim.void_relics.echo_orb = 2; // 2.0x
        boosted_sim.astral_beacon_stage = 2; // 2.0x
        boosted_sim.daily_mastery_stacks = 5; // 1.5x
        boosted_sim
            .completed_challenges
            .insert(ChallengeId::AfkAscent); // 1.35x

        let mut surge_only_sim = base_sim.clone();
        surge_only_sim.harmonic_surge_remaining_secs = 120.0; // transient -> excluded from offline

        let r_base = base_sim.claim_offline_earnings(1_700_003_600);
        let r_boosted = boosted_sim.claim_offline_earnings(1_700_003_600);
        let r_surge = surge_only_sim.claim_offline_earnings(1_700_003_600);

        assert!(r_base.energy_gained > 0.0);
        let ratio = r_boosted.energy_gained / r_base.energy_gained;
        let expected_ratio = 2.0 * 2.0 * 1.5 * 1.35;
        assert!(
            (ratio - expected_ratio).abs() < 1e-3,
            "expected permanent multiplier ratio {expected_ratio:.3}, got {ratio:.3}"
        );
        assert!(
            (r_surge.energy_gained - r_base.energy_gained).abs() < 1e-6,
            "transient Harmonic Surge must not multiply offline earnings"
        );
    }

    #[test]
    fn pre_impact_perfect_buffer_and_140ms_grace() {
        assert!((PERFECT_RELEASE_GRACE_SEC - 0.140).abs() < 1e-6);
        assert!((PERFECT_PRE_IMPACT_BUFFER_SEC - 0.085).abs() < 1e-6);

        let mut sim = Simulation::new();
        seed_energy(&mut sim, 1_000.0);
        assert!(sim.buy_upgrade(UpgradeId::Trampoline));

        // Drop orb with 0 charge remaining (falling fast toward trampoline)
        sim.orb.altitude = 40.0;
        sim.orb.current_peak = 40.0;
        sim.orb.velocity_y = -20.0;
        sim.orb.charge = 0.0;

        let mut buffered = false;
        let mut saw_perfect_triggered = false;
        for _ in 0..300 {
            let eta = sim.impact_eta_secs();
            if !buffered && eta > 0.0 && eta <= PERFECT_PRE_IMPACT_BUFFER_SEC {
                // Even with charge == 0.0 while falling, tap() arms the pre-impact buffer!
                let ev = sim.tap();
                assert!(ev.succeeded);
                assert!(!ev.is_perfect);
                assert_eq!(ev.energy_gained, 0.0);
                buffered = true;
            }
            let out = sim.step(1.0 / 60.0);
            for tp in &out.triggered_pulses {
                if tp.succeeded && tp.is_perfect {
                    saw_perfect_triggered = true;
                }
            }
            if saw_perfect_triggered {
                break;
            }
        }
        assert!(
            buffered,
            "expected orb to enter pre-impact ETA buffer window"
        );
        assert!(
            saw_perfect_triggered,
            "expected buffered tap to auto-fire Perfect Bounce in StepOutput.triggered_pulses"
        );
        assert_eq!(sim.perfect_bounces_total(), 1);
    }

    #[test]
    fn starlight_comet_spawning_and_all_three_rewards() {
        // Fresh idle sim never spawns comets
        let mut idle = Simulation::new();
        for _ in 0..1000 {
            idle.step(0.1);
        }
        assert!(idle.active_comet().is_none());
        assert_eq!(idle.energy(), 0.0);

        // Active sim deterministically spawns a comet after ~38s
        let mut sim = Simulation::new();
        sim.tap();
        let mut spawned = false;
        for _ in 0..450 {
            sim.step(0.1);
            if sim.active_comet().is_some() {
                spawned = true;
                break;
            }
        }
        assert!(
            spawned,
            "expected deterministic Starlight Comet spawn during active play"
        );

        // 1. StarlightCache awards substantial energy
        sim.active_comet = Some(CometState {
            id: 1,
            reward: CometRewardKind::StarlightCache,
            elapsed: 1.0,
            duration: COMET_DURATION_SECS,
            y_frac: 0.3,
            left_to_right: true,
        });
        let e_before = sim.energy();
        let ev_cache = sim.collect_comet().expect("collect cache");
        assert_eq!(ev_cache.reward, CometRewardKind::StarlightCache);
        assert!(ev_cache.energy_gained > 0.0);
        assert!(sim.energy() > e_before);

        // 2. HarmonicSurge adds +45s (capped at 120s), multiplies active energy by 2x, persists in save
        let normal_mult = sim.global_energy_multiplier();
        for _ in 0..4 {
            sim.active_comet = Some(CometState {
                id: 2,
                reward: CometRewardKind::HarmonicSurge,
                elapsed: 1.0,
                duration: COMET_DURATION_SECS,
                y_frac: 0.3,
                left_to_right: false,
            });
            let ev_surge = sim.collect_comet().expect("collect surge");
            assert_eq!(ev_surge.reward, CometRewardKind::HarmonicSurge);
        }
        assert!((sim.harmonic_surge_remaining_secs() - MAX_HARMONIC_SURGE_SECS).abs() < 1e-6);
        assert!((sim.global_energy_multiplier() / normal_mult - HARMONIC_SURGE_MULT).abs() < 1e-6);
        let saved = sim.to_save_json_at(1_800_000_000).expect("save surge");
        let restored = Simulation::from_save_json(&saved).expect("load surge");
        assert!((restored.harmonic_surge_remaining_secs() - MAX_HARMONIC_SURGE_SECS).abs() < 1e-6);

        // 3. ChronoSpark reduces active research duration by 900s, or falls back to 75s cache when idle
        sim.active_comet = Some(CometState {
            id: 3,
            reward: CometRewardKind::ChronoSpark,
            elapsed: 1.0,
            duration: COMET_DURATION_SECS,
            y_frac: 0.3,
            left_to_right: true,
        });
        let ev_fallback = sim.collect_comet().expect("chrono fallback");
        assert!(ev_fallback.energy_gained > 0.0);

        seed_energy(&mut sim, 10_000.0);
        let t0 = 1_800_000_000_u64;
        assert!(sim.start_research(ResearchId::OfflineVault, t0)); // 15m = 900s
        sim.active_comet = Some(CometState {
            id: 4,
            reward: CometRewardKind::ChronoSpark,
            elapsed: 1.0,
            duration: COMET_DURATION_SECS,
            y_frac: 0.3,
            left_to_right: true,
        });
        let ev_chrono = sim.collect_comet().expect("chrono spark");
        assert_eq!(ev_chrono.research_secs_reduced, 900);
        let done = sim.tick_clock(t0);
        assert_eq!(done.len(), 1);
        assert_eq!(done[0].id, ResearchId::OfflineVault);
    }

    #[test]
    fn daily_resonance_streak_48h_grace_and_day7_mastery() {
        let mut sim = Simulation::new();
        assert!(!sim.can_claim_daily_reward(0));
        assert!(!sim.can_claim_daily_reward(SECONDS_PER_DAY - 1));

        let mut day = 20_000_u64;
        let ts = |d: u64| d * SECONDS_PER_DAY + 3600;

        // Day 1 claim & duplicate same-day block
        assert!(sim.can_claim_daily_reward(ts(day)));
        let r1 = sim.claim_daily_reward(ts(day));
        assert!(r1.claimed);
        assert_eq!(r1.day_number, 1);
        assert!(r1.energy_gained >= 150.0);
        assert!(!sim.can_claim_daily_reward(ts(day)));
        assert!(!sim.claim_daily_reward(ts(day)).claimed);

        // Skip 1 full day (48h grace gap: day + 2) -> streak continues to Day 2!
        day += 2;
        let r2 = sim.claim_daily_reward(ts(day));
        assert!(r2.claimed);
        assert_eq!(r2.day_number, 2);

        // Claim Days 3..6 consecutively
        for expected_day in 3..=6 {
            day += 1;
            let r = sim.claim_daily_reward(ts(day));
            assert!(r.claimed);
            assert_eq!(r.day_number, expected_day);
        }

        // Day 7 grants +2h Energy, +4h Overdrive, +1 permanent Mastery stack, and wraps streak to 0
        day += 1;
        let r7 = sim.claim_daily_reward(ts(day));
        assert!(r7.claimed);
        assert_eq!(r7.day_number, 7);
        assert!((r7.overdrive_secs_added - 14_400.0).abs() < 1e-6);
        assert_eq!(r7.mastery_stacks_after, 1);
        assert_eq!(sim.daily_streak(), 0);
        assert!((sim.daily_mastery_multiplier() - 1.10).abs() < 1e-6);

        // Missing > 48h (day + 3) resets next claim cleanly to Day 1
        day += 1;
        assert_eq!(sim.claim_daily_reward(ts(day)).day_number, 1);
        day += 3;
        assert_eq!(sim.claim_daily_reward(ts(day)).day_number, 1);

        // Save/load preserves Daily Resonance state
        let json = sim.to_save_json_at(ts(day)).expect("save daily");
        let restored = Simulation::from_save_json(&json).expect("load daily");
        assert_eq!(restored.daily_mastery_stacks(), 1);
        assert_eq!(restored.daily_streak(), 1);
        assert!(!restored.can_claim_daily_reward(ts(day)));
        assert!(restored.can_claim_daily_reward(ts(day + 1)));
    }

    #[test]
    fn clean_challenge_resets_astral_headstart_and_accurate_readouts() {
        let mut sim = Simulation::new();
        sim.void_relics.astral_headstart = 1;
        sim.trampoline_flex = 0.8;
        sim.trampoline_flex_vel = 5.0;
        sim.perfect_grace_remaining = 0.1;
        sim.buffered_perfect_remaining = 0.1;
        sim.stage_two_fired_this_arc = true;
        sim.stage_three_fired_this_arc = true;
        sim.auto_pulse_cooldown = 0.5;
        sim.auto_buyer_cooldown = 0.4;
        sim.arc_elapsed_secs = 12.0;
        sim.last_arc_eps = 999.0;

        // PureElastic blocks rockets even with AstralHeadstart, while keeping Trampoline + AutoPulse
        sim.start_challenge(ChallengeId::PureElastic);
        assert_eq!(sim.trampoline_level(), 1);
        assert_eq!(sim.auto_pulse_level(), 1);
        assert_eq!(sim.booster_rocket_level(), 0);
        assert_eq!(sim.trampoline_flex(), 0.0);
        assert!(!sim.stage_two_fired_this_arc);
        assert!(!sim.stage_three_fired_this_arc);
        assert_eq!(sim.buffered_perfect_remaining, 0.0);
        assert_eq!(sim.last_arc_eps, 0.0);

        // FreefallSprint blocks trampoline even with AstralHeadstart
        sim.start_challenge(ChallengeId::FreefallSprint);
        assert_eq!(sim.trampoline_level(), 0);
        assert_eq!(sim.auto_pulse_level(), 1);
        assert_eq!(sim.booster_rocket_level(), 1);

        // OrbitalTrial applies 1.5x cost multiplier in next_goal_text()
        sim.void_relics.astral_headstart = 0;
        sim.start_challenge(ChallengeId::OrbitalTrial);
        assert!(
            sim.next_goal_text().contains("300"),
            "expected Trampoline cost 200*1.5=300 in next_goal_text, got: {}",
            sim.next_goal_text()
        );
        sim.exit_challenge();

        // UpgradeState::view() reflects CryoThrusters & SolarWind thrust multipliers
        sim.tick_clock(COSMIC_EVENT_WINDOW_SECS); // MeteorShower (1.0x thrust)
        let before_label = sim
            .upgrades()
            .into_iter()
            .find(|u| u.id == UpgradeId::TapThrust)
            .unwrap()
            .effect_label;
        sim.completed_research.insert(ResearchId::CryoThrusters); // +25% thrust
        sim.tick_clock(0);
        sim.current_cosmic_event = CosmicEventId::SolarWind; // +35% thrust
        let after_label = sim
            .upgrades()
            .into_iter()
            .find(|u| u.id == UpgradeId::TapThrust)
            .unwrap()
            .effect_label;
        assert_ne!(
            before_label, after_label,
            "TapThrust view should reflect CryoThrusters & SolarWind thrust boosts"
        );

        // Affordable research & void relic notification counts
        seed_energy(&mut sim, 5_000.0);
        assert!(sim.affordable_research_count() >= 1);
        sim.void_prisms = 5;
        assert!(sim.affordable_void_relic_count() >= 1);
    }

    #[test]
    fn cosmic_bounties_progress_claim_mastery_and_no_duplicates() {
        let mut sim = Simulation::new();
        let initial = sim.bounties();
        assert_eq!(initial.len(), ACTIVE_BOUNTY_SLOTS);
        let kinds: HashSet<&str> = initial.iter().map(|b| b.kind_key).collect();
        assert_eq!(
            kinds.len(),
            ACTIVE_BOUNTY_SLOTS,
            "3 active bounties must have distinct kinds"
        );

        // Force slot 0 to LandBounces(3) and verify live progress + BountyReadyEvent + claim
        sim.active_bounties[0] = ActiveBounty {
            id: 900,
            kind: BountyKind::LandBounces,
            target: 3.0,
            progress: 0.0,
            ready_notified: false,
        };
        sim.active_bounties[1] = ActiveBounty {
            id: 901,
            kind: BountyKind::ReachAltitude,
            target: 20.0,
            progress: 0.0,
            ready_notified: false,
        };
        sim.active_bounties[2] = ActiveBounty {
            id: 902,
            kind: BountyKind::CatchComets,
            target: 1.0,
            progress: 0.0,
            ready_notified: false,
        };

        // Cannot claim incomplete bounty
        assert!(!sim.claim_bounty(0).claimed);

        // Land 3 bounces -> slot 0 emits BountyReadyEvent once
        let mut ready_events = 0;
        for _ in 0..3 {
            sim.tap();
            for _ in 0..240 {
                let out = sim.step(1.0 / 60.0);
                ready_events += out.bounties_ready.iter().filter(|e| e.slot == 0).count();
                if !out.landings.is_empty() {
                    break;
                }
            }
        }
        assert_eq!(
            ready_events, 1,
            "BountyReadyEvent should emit exactly once on completion"
        );
        assert_eq!(sim.claimable_bounty_count(), 1);

        // Claim 1st & 2nd bounties, then 3rd bounty triggers every-3rd bonus (-10m Lab or +15m Overdrive)
        let rep1 = sim.claim_bounty(0);
        assert!(rep1.claimed && rep1.energy_gained > 0.0);
        assert_eq!(rep1.bounties_completed_total, 1);

        // Ensure replacement maintains 3 unique kinds
        let after_kinds: HashSet<BountyKind> = sim.active_bounties.iter().map(|b| b.kind).collect();
        assert_eq!(after_kinds.len(), ACTIVE_BOUNTY_SLOTS);

        // Complete CatchComets via collect_comet()
        sim.active_comet = Some(CometState {
            id: 77,
            reward: CometRewardKind::StarlightCache,
            elapsed: 1.0,
            duration: COMET_DURATION_SECS,
            y_frac: 0.3,
            left_to_right: true,
        });
        assert!(sim.collect_comet().is_some());
        let rep2 = sim.claim_bounty(2);
        assert!(rep2.claimed && rep2.bounties_completed_total == 2);

        // 3rd bounty with active research shaves 600s off Lab timer
        seed_energy(&mut sim, 10_000.0);
        let t0 = 1_800_000_000_u64;
        assert!(sim.start_research(ResearchId::OfflineVault, t0)); // 900s
        sim.active_bounties[1].progress = sim.active_bounties[1].target;
        let rep3 = sim.claim_bounty(1);
        assert!(rep3.claimed && rep3.bounties_completed_total == 3);
        assert_eq!(rep3.bonus_research_secs, 600);
        assert_eq!(sim.active_research[0].duration_secs, 300);

        // 5 completed bounties grants +5% permanent Bounty Mastery
        sim.bounties_completed_total = 4;
        sim.active_bounties[0].progress = sim.active_bounties[0].target;
        let rep5 = sim.claim_bounty(0);
        assert_eq!(rep5.bounties_completed_total, 5);
        assert!((sim.bounty_mastery_multiplier() - 1.05).abs() < 1e-6);
    }

    #[test]
    fn orb_skins_and_trail_styles_unlock_gating_and_persistence() {
        let mut sim = Simulation::new();
        assert_eq!(sim.orb_skins().len(), 6);
        assert_eq!(sim.trail_styles().len(), 4);
        assert_eq!(sim.active_orb_skin(), OrbSkinId::VaporPulse);
        assert_eq!(sim.active_trail_style(), TrailStyleId::SilkRibbon);

        // Locked cosmetics cannot be equipped
        assert!(!sim.equip_orb_skin(OrbSkinId::SakuraBloom));
        assert!(!sim.equip_orb_skin(OrbSkinId::PrismFacet));
        assert!(!sim.equip_orb_skin(OrbSkinId::SolarHalo));
        assert!(!sim.equip_orb_skin(OrbSkinId::VoidEclipse));
        assert!(!sim.equip_orb_skin(OrbSkinId::AstralCrown));
        assert!(!sim.equip_trail_style(TrailStyleId::StarlightBeads));
        assert!(!sim.equip_trail_style(TrailStyleId::PrismHelix));
        assert!(!sim.equip_trail_style(TrailStyleId::NebulaMist));

        // Meet unlock conditions & equip
        sim.orb.best_altitude = 120.0;
        sim.total_rings_collected = 25;
        sim.perfect_bounces_total = 15;
        sim.cosmic_fold_count = 1;
        sim.daily_mastery_stacks = 1;
        sim.lifetime_bounces = 25;
        sim.lifetime_prestiges = 1;
        sim.completed_challenges.insert(ChallengeId::AfkAscent);

        assert!(sim.equip_orb_skin(OrbSkinId::SakuraBloom));
        assert!(sim.equip_orb_skin(OrbSkinId::PrismFacet));
        assert!(sim.equip_orb_skin(OrbSkinId::SolarHalo));
        assert!(sim.equip_orb_skin(OrbSkinId::VoidEclipse));
        assert!(sim.equip_orb_skin(OrbSkinId::AstralCrown));
        assert!(sim.equip_trail_style(TrailStyleId::StarlightBeads));
        assert!(sim.equip_trail_style(TrailStyleId::PrismHelix));
        assert!(sim.equip_trail_style(TrailStyleId::NebulaMist));

        let json = sim.to_save_json_at(1_800_000_000).expect("save cosmetics");
        let restored = Simulation::from_save_json(&json).expect("load cosmetics");
        assert_eq!(restored.active_orb_skin(), OrbSkinId::AstralCrown);
        assert_eq!(restored.active_trail_style(), TrailStyleId::NebulaMist);
    }

    #[test]
    fn supporter_pack_perks_lab_slot_24h_2x_offline_and_cosmetics() {
        let mut base = Simulation::new();
        assert!(!base.supporter_pack_owned());
        assert_eq!(base.max_research_slots(), 1);
        seed_energy(&mut base, 1_000_000.0);
        assert!(base.buy_upgrade(UpgradeId::Trampoline));
        assert!(base.buy_upgrade(UpgradeId::AutoPulse));
        assert!(base.buy_upgrade(UpgradeId::OrbitalDrones));
        base.run_best_altitude = 500.0;
        base.orb.best_altitude = 500.0;
        base.last_saved_unix_secs = 1_700_000_000;
        base.last_eps_snapshot = 0.0;

        let mut supporter = base.clone();
        supporter.set_supporter_pack_owned(true);

        // 1. +1 Research Lab slot (2 base, 3 with LabMultiplexer)
        assert_eq!(supporter.max_research_slots(), 2);
        supporter
            .completed_research
            .insert(ResearchId::LabMultiplexer);
        assert_eq!(supporter.max_research_slots(), 3);

        // 2. All Orb Skins & Trail Styles immediately unlocked
        assert!(supporter.orb_skins().iter().all(|s| s.unlocked));
        assert!(supporter.trail_styles().iter().all(|t| t.unlocked));
        assert!(supporter.equip_orb_skin(OrbSkinId::VoidEclipse));
        assert!(supporter.equip_trail_style(TrailStyleId::PrismHelix));

        // 3. 24h offline cap + automatic 2.0x multiplier (over 20h offline: base caps at 8h, supporter gets full 20h * 2x)
        let after_20h = 1_700_000_000 + 20 * 3600;
        let rep_base = base.claim_offline_earnings(after_20h);
        let rep_sup = supporter.claim_offline_earnings(after_20h);
        assert_eq!(rep_base.elapsed_secs, 8 * 3600);
        assert_eq!(rep_sup.elapsed_secs, 20 * 3600);
        let expected_ratio = (20.0 / 8.0) * 2.0;
        let actual_ratio = rep_sup.energy_gained / rep_base.energy_gained;
        assert!(
            (actual_ratio - expected_ratio).abs() < 1e-3,
            "expected supporter 20h 2x ratio {expected_ratio:.2}, got {actual_ratio:.2}"
        );
        // Supporter cannot double again on top of automatic 2x
        assert_eq!(supporter.claim_offline_double_bonus(), 0.0);

        // Persists cleanly across save/load
        let json = supporter
            .to_save_json_at(after_20h)
            .expect("save supporter");
        let restored = Simulation::from_save_json(&json).expect("load supporter");
        assert!(restored.supporter_pack_owned());
        assert_eq!(restored.active_orb_skin(), OrbSkinId::VoidEclipse);
    }

    #[test]
    fn progression_pacing_early_mid_late_cliffs_and_no_dead_zones() {
        // Act I: 5 minutes of active tapping + buying cheapest upgrades cleanly unlocks Trampoline
        let mut act1 = Simulation::new();
        for _step in 0..(5 * 60 * 30) {
            if act1.orb().charge >= 1.0
                && (act1.orb().velocity_y >= 0.0 || act1.orb().altitude <= 0.01)
            {
                act1.tap();
            }
            act1.step(1.0 / 30.0);
            for id in [
                UpgradeId::Trampoline,
                UpgradeId::TapThrust,
                UpgradeId::ImpactValue,
                UpgradeId::PulseCharge,
            ] {
                if act1.upgrades().iter().any(|u| u.id == id && u.can_afford) {
                    act1.buy_upgrade(id);
                }
            }
        }
        assert!(
            act1.trampoline_level() >= 1,
            "Act I 5-min active play should unlock Vapor Trampoline"
        );
        assert!(
            act1.lifetime_best_altitude() >= 25.0,
            "Act I 5-min active play should climb past 25m Sky Ring, got {:.1}m",
            act1.lifetime_best_altitude()
        );

        // Act I -> II: Mid-game rocket + Stage-2 build cleanly crosses 2.5km Horizon Shift gate
        let mut act2 = Simulation::new();
        act2.upgrades.trampoline = 5;
        act2.upgrades.tap_thrust = 6;
        act2.upgrades.pulse_charge = 4;
        act2.upgrades.impact_value = 5;
        act2.upgrades.auto_pulse = 3;
        act2.upgrades.booster_rocket = 4;
        act2.upgrades.stage_two_booster = 3;
        act2.orb.max_charge = act2.effective_max_charge();
        act2.orb.charge = act2.orb.max_charge as f64;
        for _ in 0..1200 {
            act2.step(1.0 / 30.0);
        }
        assert!(
            act2.can_prestige(),
            "Act I->II Stage-2 rocket build should reach 2.5km prestige gate, got {:.1}m",
            act2.run_best_altitude()
        );

        // Act III: Endgame Cosmic Fold + Warp Drive + Stage-3 Warp cleanly reaches 10Gm Infinite Vapor
        let mut act3 = Simulation::new();
        act3.upgrades.trampoline = 12;
        act3.upgrades.tap_thrust = 18;
        act3.upgrades.pulse_charge = 10;
        act3.upgrades.auto_pulse = 8;
        act3.upgrades.booster_rocket = 12;
        act3.upgrades.stage_two_booster = 10;
        act3.upgrades.stage_three_warp = 16;
        act3.prestige_upgrades.warp_thrust = 28;
        act3.completed_research.insert(ResearchId::CryoThrusters);
        act3.completed_research.insert(ResearchId::WarpCooling);
        act3.active_core = FlightCore::Slam;
        act3.orb.max_charge = act3.effective_max_charge();
        act3.orb.charge = act3.orb.max_charge as f64;
        for _ in 0..900 {
            act3.step(1.0 / 30.0);
        }
        assert!(
            act3.lifetime_best_altitude() >= ASTRAL_BEACON_FINAL_ALTITUDE,
            "Act III endgame build should reach 10Gm Infinite Vapor, got {}",
            format_altitude(act3.lifetime_best_altitude())
        );
    }

    #[test]
    fn m10_backward_compatible_save_migration() {
        // v5 pre-M10 save without bounties/cosmetics/supporter fields loads cleanly with defaults & 3 bounties
        let pre_m10_save = r#"{
            "version": 5,
            "chamber_mode": "SkyClimb",
            "energy": 2500.0,
            "total_energy": 5000.0,
            "total_bounces": 30,
            "best_altitude": 150.0,
            "run_best_altitude": 150.0,
            "run_total_energy": 5000.0,
            "trampoline": 2,
            "tap_thrust": 2,
            "pulse_charge": 1,
            "impact_value": 2,
            "auto_pulse": 1,
            "booster_rocket": 0,
            "starlight_shards": 0,
            "prestige_count": 0,
            "warp_thrust": 0,
            "starlight_yield": 0,
            "hyper_core": 0,
            "meteor_mastery": 0
        }"#;
        let sim = Simulation::from_save_json(pre_m10_save).expect("pre-m10 migration");
        assert_eq!(sim.bounties().len(), ACTIVE_BOUNTY_SLOTS);
        assert_eq!(sim.bounties_completed_total(), 0);
        assert_eq!(sim.active_orb_skin(), OrbSkinId::VaporPulse);
        assert_eq!(sim.active_trail_style(), TrailStyleId::SilkRibbon);
        assert!(!sim.supporter_pack_owned());
        // SakuraBloom unlocked via migrated best_altitude >= 100m, StarlightBeads via lifetime_bounces >= 25
        assert!(
            sim.orb_skins()
                .iter()
                .any(|s| s.id == OrbSkinId::SakuraBloom && s.unlocked)
        );
        assert!(
            sim.trail_styles()
                .iter()
                .any(|t| t.id == TrailStyleId::StarlightBeads && t.unlocked)
        );
    }

    #[test]
    fn aurora_updrafts_boost_climbing_and_award_burst_once_per_arc() {
        // Opening bounces (< 38m) never trigger Aurora Updrafts
        let mut opening = Simulation::new();
        for _ in 0..5 {
            opening.tap();
        }
        let mut saw_early_updraft = false;
        for _ in 0..300 {
            let out = opening.step(1.0 / 60.0);
            if !out.updrafts.is_empty() {
                saw_early_updraft = true;
            }
        }
        assert!(
            !saw_early_updraft,
            "opening bounces below 38m must not trigger Aurora Updrafts"
        );

        // Climbing into Band 0 (38m..54m) emits UpdraftEvent once per arc and Vela doubles lift + energy
        let mut normal = Simulation::new();
        normal.orb.altitude = 34.0;
        normal.orb.velocity_y = 28.0;
        normal.orb.current_peak = 34.0;

        let mut vela = normal.clone();
        vela.unlocked_constellations.insert(ConstellationId::Vela);

        let mut normal_updrafts = Vec::new();
        let mut vela_updrafts = Vec::new();
        let mut saw_in_updraft = false;
        for _ in 0..240 {
            let out_n = normal.step(1.0 / 60.0);
            normal_updrafts.extend(out_n.updrafts);
            if normal.orb().in_updraft {
                saw_in_updraft = true;
            }
            let out_v = vela.step(1.0 / 60.0);
            vela_updrafts.extend(out_v.updrafts);
        }
        assert!(
            saw_in_updraft,
            "expected orb.in_updraft == true while climbing inside band 0"
        );
        assert_eq!(
            normal_updrafts.len(),
            1,
            "Band 0 updraft must fire exactly once per arc"
        );
        assert_eq!(normal_updrafts[0].band_index, 0);
        assert!(normal_updrafts[0].energy_gained > 0.0);
        assert_eq!(vela_updrafts.len(), 1);
        assert!(
            vela.lifetime_best_altitude() > normal.lifetime_best_altitude() + 1.0,
            "Vela 56% updraft lift should extend climb apex higher than normal 28% lift"
        );
        assert!(
            (vela_updrafts[0].energy_gained / normal_updrafts[0].energy_gained - 2.0).abs() < 1e-3,
            "Vela should award 2.0x Updraft burst Energy"
        );
    }

    #[test]
    fn starlight_constellations_all_six_synergies_and_persistence() {
        let mut sim = Simulation::new();
        assert_eq!(sim.constellations().len(), 6);
        sim.starlight_shards = 1_000;

        // Purchase all 6 Constellations
        for id in ConstellationId::ALL {
            assert!(sim.buy_constellation(id));
            assert!(!sim.buy_constellation(id)); // one-time permanent unlock
        }
        assert_eq!(sim.unlocked_constellation_count(), 6);

        // 1. Lyra: Every 3rd Perfect Bounce refunds +1 Charge and grants +40% Perfect Energy
        seed_energy(&mut sim, 10_000.0);
        assert!(sim.buy_upgrade(UpgradeId::Trampoline));
        sim.perfect_bounces_total = 2; // next perfect is #3!
        sim.orb.charge = 3.0;
        sim.trampoline_contact = TrampolineContactState {
            elapsed: 0.02,
            duration: TRAMPOLINE_CONTACT_DURATION,
            dip_amp: 0.6,
            launch_vy: 20.0,
            launch_gravity: GRAVITY,
            ignite_rocket: false,
            rocket_burn_duration: 0.0,
        };
        let p3 = sim.tap();
        assert!(p3.is_perfect);
        assert!(
            (sim.orb().charge - 3.0).abs() < 1e-6,
            "Lyra 3rd Perfect Bounce should refund +1 Charge (net 0 spent)"
        );

        // 2. Cygnus: Auto-captures Starlight Comet at >= 75% progress inside step()
        sim.active_comet = Some(CometState {
            id: 50,
            reward: CometRewardKind::StarlightCache,
            elapsed: COMET_DURATION_SECS * 0.76,
            duration: COMET_DURATION_SECS,
            y_frac: 0.3,
            left_to_right: true,
        });
        let out_cyg = sim.step(1.0 / 60.0);
        assert_eq!(
            out_cyg.auto_collected_comets.len(),
            1,
            "Cygnus must auto-capture comet at >= 75% progress"
        );
        assert!(sim.active_comet().is_none());

        // 3 & 5. Draco (+35% slam >=1.5x + extra streak) & Orion (+25% landing per 4 rings)
        let mut base_land = Simulation::new();
        seed_energy(&mut base_land, 10_000.0);
        assert!(base_land.buy_upgrade(UpgradeId::Trampoline));
        base_land.orb.altitude = 1.0;
        base_land.orb.velocity_y = -60.0;
        base_land.orb.current_peak = 300.0;
        base_land.peak_meteor_intensity = 0.8; // meteor_mult = 1 + 1.2*0.8 = 1.96 >= 1.5
        base_land.rings_collected_this_arc = 4;

        let mut draco_orion = base_land.clone();
        draco_orion
            .unlocked_constellations
            .insert(ConstellationId::Draco);
        draco_orion
            .unlocked_constellations
            .insert(ConstellationId::Orion);

        let mut l_base = None;
        let mut l_do = None;
        for _ in 0..20 {
            if l_base.is_none() {
                l_base = base_land.step(1.0 / 60.0).landings.into_iter().next();
            }
            if l_do.is_none() {
                l_do = draco_orion.step(1.0 / 60.0).landings.into_iter().next();
            }
        }
        let lb = l_base.expect("base landing");
        let ldo = l_do.expect("draco+orion landing");
        assert!((ldo.meteor_multiplier / lb.meteor_multiplier - 1.35).abs() < 1e-3);
        assert!((ldo.energy_gained / lb.energy_gained - (1.35 * 1.25)).abs() < 1e-3);
        assert_eq!(
            draco_orion.bounce_streak(),
            base_land.bounce_streak() + 1,
            "Draco must grant +1 extra Bounce Streak on 1.5x+ Meteor Slam"
        );

        // 6. Cassiopeia (+25% Drone EPS & +25% Prestige Shards)
        let mut cass_base = Simulation::new();
        seed_energy(&mut cass_base, 1_000_000.0);
        assert!(cass_base.buy_upgrade(UpgradeId::OrbitalDrones));
        cass_base.run_best_altitude = 10_000.0;
        cass_base.run_total_energy = 1_000_000.0;
        let mut cass_on = cass_base.clone();
        cass_on
            .unlocked_constellations
            .insert(ConstellationId::Cassiopeia);
        assert!((cass_on.drone_eps() / cass_base.drone_eps() - 1.25).abs() < 1e-3);
        assert!(cass_on.pending_prestige_shards() > cass_base.pending_prestige_shards());

        // Constellations persist across BOTH Horizon Shift and Cosmic Fold AND save/load!
        sim.run_best_altitude = 2_000_000.0;
        sim.fold_best_altitude = 2_000_000.0;
        sim.orb.best_altitude = 2_000_000.0;
        assert!(sim.prestige() >= 1);
        assert_eq!(sim.unlocked_constellation_count(), 6);
        assert!(sim.cosmic_fold() >= 1);
        assert_eq!(sim.unlocked_constellation_count(), 6);
        let json = sim.to_save_json_at(1_800_000_000).expect("save m11");
        let restored = Simulation::from_save_json(&json).expect("load m11");
        assert_eq!(restored.unlocked_constellation_count(), 6);
    }

    #[test]
    fn m11_backward_compatible_save_migration() {
        let pre_m11 = r#"{
            "version": 5,
            "chamber_mode": "SkyClimb",
            "energy": 1000.0,
            "total_energy": 2000.0,
            "total_bounces": 15,
            "best_altitude": 90.0,
            "run_best_altitude": 90.0,
            "run_total_energy": 2000.0,
            "trampoline": 1,
            "tap_thrust": 1,
            "pulse_charge": 0,
            "impact_value": 1,
            "auto_pulse": 0,
            "booster_rocket": 0,
            "starlight_shards": 20,
            "prestige_count": 1,
            "warp_thrust": 0,
            "starlight_yield": 0,
            "hyper_core": 0,
            "meteor_mastery": 0
        }"#;
        let sim = Simulation::from_save_json(pre_m11).expect("pre-m11 migration");
        assert_eq!(sim.unlocked_constellation_count(), 0);
        assert_eq!(sim.constellations().len(), 6);
        assert_eq!(sim.affordable_constellation_count(), 2); // Lyra (5) and Cygnus (12)
        assert!(!sim.orb().in_updraft);
    }

    #[test]
    fn afk_ascent_does_not_grant_permanent_free_upgrades_on_exit() {
        let mut sim = Simulation::new();
        assert_eq!(sim.trampoline_level(), 0);
        assert_eq!(sim.auto_pulse_level(), 0);

        sim.start_challenge(ChallengeId::AfkAscent);
        // Trial provides effective Lv 1 Trampoline + Auto-Thruster without permanently mutating owned levels
        assert_eq!(sim.trampoline_level(), 0);
        assert_eq!(sim.auto_pulse_level(), 0);
        assert_eq!(sim.effective_trampoline_level(), 1);
        assert_eq!(sim.effective_auto_pulse_level(), 1);

        // Verify auto-pulse fires and orb climbs & rebounds during AFK Ascent
        let mut saw_auto_pulse = false;
        let mut saw_trampoline_landing = false;
        for _ in 0..360 {
            let out = sim.step(1.0 / 60.0);
            if !out.auto_pulses.is_empty() {
                saw_auto_pulse = true;
            }
            for l in &out.landings {
                if l.used_trampoline {
                    saw_trampoline_landing = true;
                }
            }
        }
        assert!(saw_auto_pulse, "AFK Ascent must fire effective auto-pulses");
        assert!(
            saw_trampoline_landing,
            "AFK Ascent must rebound on effective trampoline"
        );

        // Exiting AFK Ascent cleanly restores player to their real owned levels (0)
        sim.exit_challenge();
        assert_eq!(sim.trampoline_level(), 0);
        assert_eq!(sim.auto_pulse_level(), 0);
        assert_eq!(sim.effective_trampoline_level(), 0);
        assert_eq!(sim.effective_auto_pulse_level(), 0);
    }

    #[test]
    fn challenge_disabled_upgrades_cannot_be_bought_or_auto_bought() {
        // 1. FreefallSprint disables Trampoline + blocks MeteorMastery free trampoline
        let mut sim = Simulation::new();
        sim.starlight_shards = 100;
        assert!(sim.buy_prestige_upgrade(PrestigeUpgradeId::AutoBuyer));
        assert!(sim.auto_buyer_enabled());
        sim.start_challenge(ChallengeId::FreefallSprint);
        seed_energy(&mut sim, 1e12);
        assert!(sim.is_upgrade_disabled_by_challenge(UpgradeId::Trampoline));
        assert_eq!(
            sim.buy_upgrade_bulk(UpgradeId::Trampoline, BulkMode::One),
            0
        );
        assert!(!sim.buy_upgrade(UpgradeId::Trampoline));
        assert!(sim.buy_prestige_upgrade(PrestigeUpgradeId::MeteorMastery));
        assert_eq!(sim.trampoline_level(), 0);
        assert_eq!(sim.effective_trampoline_level(), 0);
        let tramp_view = sim
            .upgrades()
            .into_iter()
            .find(|u| u.id == UpgradeId::Trampoline)
            .expect("trampoline view");
        assert!(!tramp_view.can_afford);
        assert_eq!(tramp_view.effect_label, "Disabled in Trial");
        for _ in 0..120 {
            let out = sim.step(0.1);
            assert!(
                !out.auto_bought.contains(&UpgradeId::Trampoline),
                "Auto-buyer must never buy disabled Trampoline in FreefallSprint"
            );
        }
        assert_eq!(sim.trampoline_level(), 0);

        // 2. PureElastic disables BoosterRocket, StageTwoBooster, StageThreeWarp
        sim.start_challenge(ChallengeId::PureElastic);
        seed_energy(&mut sim, 1e15);
        for rocket_id in [
            UpgradeId::BoosterRocket,
            UpgradeId::StageTwoBooster,
            UpgradeId::StageThreeWarp,
        ] {
            assert!(sim.is_upgrade_disabled_by_challenge(rocket_id));
            assert_eq!(sim.buy_upgrade_bulk(rocket_id, BulkMode::One), 0);
        }
        for _ in 0..120 {
            let out = sim.step(0.1);
            assert!(!out.auto_bought.contains(&UpgradeId::BoosterRocket));
            assert!(!out.auto_bought.contains(&UpgradeId::StageTwoBooster));
            assert!(!out.auto_bought.contains(&UpgradeId::StageThreeWarp));
        }

        // 3. SingleCharge disables PulseCharge
        sim.start_challenge(ChallengeId::SingleCharge);
        seed_energy(&mut sim, 1e12);
        assert!(sim.is_upgrade_disabled_by_challenge(UpgradeId::PulseCharge));
        assert_eq!(
            sim.buy_upgrade_bulk(UpgradeId::PulseCharge, BulkMode::One),
            0
        );
        for _ in 0..120 {
            let out = sim.step(0.1);
            assert!(!out.auto_bought.contains(&UpgradeId::PulseCharge));
        }
        assert_eq!(sim.upgrades.pulse_charge, 0);
    }

    #[test]
    fn offline_overdrive_is_prorated_over_capped_duration() {
        let mut base = Simulation::new();
        seed_energy(&mut base, 1_000_000.0);
        assert!(base.buy_upgrade(UpgradeId::Trampoline));
        assert!(base.buy_upgrade(UpgradeId::AutoPulse));
        assert!(base.buy_upgrade(UpgradeId::OrbitalDrones));
        base.run_best_altitude = 400.0;
        base.orb.best_altitude = 400.0;
        base.last_saved_unix_secs = 1_700_000_000;
        base.last_eps_snapshot = 0.0;

        // 4-hour offline duration (14,400s)
        let away_secs = 4 * 3600_u64;
        let t_now = base.last_saved_unix_secs + away_secs;

        // No Overdrive -> 1.0x
        let mut no_od = base.clone();
        let rep_none = no_od.claim_offline_earnings(t_now);

        // 1 hour Overdrive during 4h offline -> od_frac = 0.25 -> 1.0 + 0.5 * 0.25 = 1.125x
        let mut partial_od = base.clone();
        partial_od.overdrive_remaining_secs = 3600.0;
        let rep_partial = partial_od.claim_offline_earnings(t_now);

        // Full 4+ hours Overdrive -> od_frac = 1.0 -> 1.50x
        let mut full_od = base.clone();
        full_od.overdrive_remaining_secs = 18_000.0;
        let rep_full = full_od.claim_offline_earnings(t_now);

        assert!(rep_none.energy_gained > 0.0);
        let ratio_partial = rep_partial.energy_gained / rep_none.energy_gained;
        let ratio_full = rep_full.energy_gained / rep_none.energy_gained;
        assert!(
            (ratio_partial - 1.125).abs() < 1e-4,
            "expected partial Overdrive ratio 1.125, got {ratio_partial:.6}"
        );
        assert!(
            (ratio_full - OVERDRIVE_ENERGY_MULT).abs() < 1e-4,
            "expected full Overdrive ratio {OVERDRIVE_ENERGY_MULT}, got {ratio_full:.6}"
        );
        assert_eq!(partial_od.overdrive_remaining_secs(), 0.0);
        assert!((full_od.overdrive_remaining_secs() - 3600.0).abs() < 1e-6);
    }
}
