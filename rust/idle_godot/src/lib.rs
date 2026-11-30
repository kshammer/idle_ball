use godot::prelude::*;
use idle_core::{
    ASTRAL_BEACON_MAX_STAGE, BountyReadyEvent, BountyView, BulkMode, ChallengeCompleteEvent,
    ChallengeId, ChallengeView, ChamberMode, CometCollectEvent, ConstellationId, ConstellationView,
    FlightCore, LandingEvent, MilestoneUnlockEvent, MilestoneView, OrbSkinId, OrbSkinView,
    PeakEvent, PrestigeUpgradeId, PrestigeUpgradeView, PulseEvent, ResearchCompleteEvent,
    ResearchId, ResearchView, RingCollectEvent, Simulation, SkyRingView, TrailStyleId,
    TrailStyleView, UpdraftEvent, UpgradeId, UpgradeView, VoidRelicId, VoidRelicView,
    ZoneUnlockEvent, astral_beacon_stage_cost, astral_beacon_stage_name, format_altitude,
    format_duration_secs, format_number, format_rate,
};

struct CosmicPulseExtension;

#[gdextension]
unsafe impl ExtensionLibrary for CosmicPulseExtension {}

/// Godot 4.5 node wrapper around the pure-Rust `idle_core::Simulation`.
#[derive(GodotClass)]
#[class(base = Node)]
pub struct IdleSim {
    sim: Simulation,
    base: Base<Node>,
}

#[godot_api]
impl INode for IdleSim {
    fn init(base: Base<Node>) -> Self {
        Self {
            sim: Simulation::new(),
            base,
        }
    }
}

#[godot_api]
impl IdleSim {
    /// Advances the simulation by `dt` seconds and returns landing, peak, ring, milestone, and zone events.
    #[func]
    pub fn step_sim(&mut self, dt: f64) -> VarDictionary {
        let output = self.sim.step(dt as f32);
        let landings: Array<VarDictionary> = output.landings.iter().map(landing_to_dict).collect();
        let peaks: Array<VarDictionary> = output.peaks.iter().map(peak_to_dict).collect();
        let auto_pulses: Array<VarDictionary> =
            output.auto_pulses.iter().map(pulse_to_dict).collect();
        let triggered_pulses: Array<VarDictionary> =
            output.triggered_pulses.iter().map(pulse_to_dict).collect();
        let zone_unlocks: Array<VarDictionary> = output
            .zone_unlocks
            .iter()
            .map(zone_unlock_to_dict)
            .collect();
        let rings: Array<VarDictionary> = output.rings.iter().map(ring_event_to_dict).collect();
        let updrafts: Array<VarDictionary> =
            output.updrafts.iter().map(updraft_event_to_dict).collect();
        let auto_collected_comets: Array<VarDictionary> = output
            .auto_collected_comets
            .iter()
            .map(comet_collect_to_dict)
            .collect();
        let milestones: Array<VarDictionary> = output
            .milestones
            .iter()
            .map(milestone_unlock_to_dict)
            .collect();
        let challenges_completed: Array<VarDictionary> = output
            .challenges_completed
            .iter()
            .map(challenge_complete_to_dict)
            .collect();
        let bounties_ready: Array<VarDictionary> = output
            .bounties_ready
            .iter()
            .map(bounty_ready_to_dict)
            .collect();
        let auto_bought: Array<GString> = output
            .auto_bought
            .iter()
            .map(|id| GString::from(id.as_key()))
            .collect();

        vdict! {
            "landings" => &landings,
            "peaks" => &peaks,
            "auto_pulses" => &auto_pulses,
            "triggered_pulses" => &triggered_pulses,
            "zone_unlocks" => &zone_unlocks,
            "rings" => &rings,
            "updrafts" => &updrafts,
            "auto_collected_comets" => &auto_collected_comets,
            "milestones" => &milestones,
            "challenges_completed" => &challenges_completed,
            "bounties_ready" => &bounties_ready,
            "auto_bought" => &auto_bought,
            "rocket_ignited" => output.rocket_ignited,
            "stage_two_ignited" => output.stage_two_ignited,
            "stage_three_ignited" => output.stage_three_ignited,
        }
    }

    /// Spends 1 Charge to boost the orb upward (scoring Perfect Bounce during trampoline sweet spot).
    #[func]
    pub fn tap(&mut self) -> VarDictionary {
        let ev = self.sim.tap();
        pulse_to_dict(&ev)
    }

    /// Attempts to purchase one level of the upgrade identified by `key`.
    #[func]
    pub fn buy_upgrade(&mut self, key: GString) -> bool {
        let Some(id) = UpgradeId::from_key(&key.to_string()) else {
            return false;
        };
        self.sim.buy_upgrade(id)
    }

    /// Attempts to purchase upgrades in bulk (`mode`: 1 = x1, 10 = x10, 0 = MAX). Returns levels bought.
    #[func]
    pub fn buy_upgrade_bulk(&mut self, key: GString, mode: i64) -> i64 {
        let Some(id) = UpgradeId::from_key(&key.to_string()) else {
            return 0;
        };
        i64::from(self.sim.buy_upgrade_bulk(id, BulkMode::from_i64(mode)))
    }

    /// Toggles the prestige Quantum Broker auto-buyer on/off.
    #[func]
    pub fn set_auto_buyer_enabled(&mut self, enabled: bool) {
        self.sim.set_auto_buyer_enabled(enabled);
    }

    /// Swaps the active Flight Core (`pulse`, `harvester`, or `slam`).
    #[func]
    pub fn set_flight_core(&mut self, key: GString) -> bool {
        let Some(core) = FlightCore::from_key(&key.to_string()) else {
            return false;
        };
        self.sim.set_active_core(core);
        true
    }

    /// Returns all 3 swappable Flight Cores with active status and bonus summary.
    #[func]
    pub fn get_flight_cores(&self) -> Array<VarDictionary> {
        let active = self.sim.active_core();
        FlightCore::ALL
            .iter()
            .map(|&core| {
                vdict! {
                    "key" => core.as_key(),
                    "name" => core.name(),
                    "summary" => core.summary(),
                    "active" => core == active,
                }
            })
            .collect()
    }

    /// Returns a dictionary containing HUD metrics, orb state, zone progress, streak, and formatted labels.
    #[func]
    pub fn get_hud_snapshot(&self) -> VarDictionary {
        let orb = self.sim.orb();
        let energy = self.sim.energy();
        let total_energy = self.sim.total_energy();
        let energy_per_sec = self.sim.energy_per_sec();
        let chamber_mode = match self.sim.chamber_mode() {
            ChamberMode::SkyClimb => "SkyClimb",
        };
        let zone = self.sim.sky_zone();
        let next_zone = self.sim.next_sky_zone();
        let next_zone_alt_fmt =
            next_zone.map_or_else(String::new, |z| format_altitude(z.min_altitude));

        let zone_progress_frac = match next_zone {
            Some(nz) => {
                let span = (nz.min_altitude - zone.min_altitude).max(1.0);
                ((orb.best_altitude - zone.min_altitude) / span).clamp(0.0, 1.0)
            }
            None => 1.0,
        };
        let prestige_progress_frac =
            (self.sim.run_best_altitude() / idle_core::PRESTIGE_MIN_ALTITUDE).clamp(0.0, 1.0);

        let (cosmic_ev, cosmic_rem) = self.sim.current_cosmic_event();
        let od_secs = self.sim.overdrive_remaining_secs();
        let surge_secs = self.sim.harmonic_surge_remaining_secs();
        let comet = self.sim.active_comet();
        let next_goal = self.sim.next_goal_text();
        let active_ch = self.sim.active_challenge();
        let active_ch_target_fmt =
            active_ch.map_or_else(String::new, |c| format_altitude(c.target_altitude()));
        let beacon_stage = self.sim.astral_beacon_stage();
        let beacon_next_cost_fmt = if beacon_stage >= ASTRAL_BEACON_MAX_STAGE {
            "COMPLETE".to_string()
        } else {
            format!(
                "{} ⚡",
                format_number(astral_beacon_stage_cost(beacon_stage))
            )
        };

        vdict! {
            "energy" => energy,
            "energy_formatted" => format_number(energy).as_str(),
            "total_energy" => total_energy,
            "total_energy_formatted" => format_number(total_energy).as_str(),
            "energy_per_sec" => energy_per_sec,
            "eps_formatted" => format_rate(energy_per_sec).as_str(),
            "drone_eps" => self.sim.drone_eps(),
            "total_bounces" => i64::try_from(self.sim.total_bounces()).unwrap_or(i64::MAX),
            "lifetime_bounces" => i64::try_from(self.sim.lifetime_bounces()).unwrap_or(i64::MAX),
            "chamber_mode" => chamber_mode,
            "altitude" => orb.altitude,
            "altitude_formatted" => format_altitude(orb.altitude).as_str(),
            "velocity_y" => orb.velocity_y,
            "charge" => orb.charge,
            "max_charge" => i64::from(orb.max_charge),
            "current_peak" => orb.current_peak,
            "current_peak_formatted" => format_altitude(orb.current_peak).as_str(),
            "best_altitude" => orb.best_altitude,
            "best_altitude_formatted" => format_altitude(orb.best_altitude).as_str(),
            "flash" => f64::from(orb.flash),
            "boost" => f64::from(orb.boost),
            "trampoline_level" => i64::from(self.sim.effective_trampoline_level()),
            "trampoline_flex" => f64::from(self.sim.trampoline_flex()),
            "trampoline_contact" => f64::from(orb.trampoline_contact),
            "trampoline_perfect_window" => self.sim.trampoline_perfect_window(),
            "trampoline_impact_eta" => f64::from(self.sim.impact_eta_secs()),
            "squash_x" => f64::from(orb.squash_x),
            "rocket_burn_remaining" => f64::from(orb.rocket_burn_remaining),
            "rocket_burn_duration" => f64::from(orb.rocket_burn_duration),
            "stage_two_active" => orb.stage_two_active,
            "stage_three_active" => orb.stage_three_active,
            "meteor_intensity" => f64::from(orb.meteor_intensity),
            "in_updraft" => orb.in_updraft,
            "auto_pulse_level" => i64::from(self.sim.effective_auto_pulse_level()),
            "booster_rocket_level" => i64::from(self.sim.effective_booster_rocket_level()),
            "orbital_drones_level" => i64::from(self.sim.orbital_drones_level()),
            "stage_two_level" => i64::from(self.sim.effective_stage_two_level()),
            "kinetic_capacitor_level" => i64::from(self.sim.kinetic_capacitor_level()),
            "stage_three_level" => i64::from(self.sim.effective_stage_three_level()),
            "active_core_key" => self.sim.active_core().as_key(),
            "active_core_name" => self.sim.active_core().name(),
            "cosmic_event_name" => cosmic_ev.name(),
            "cosmic_event_effect" => cosmic_ev.short_effect(),
            "cosmic_event_remaining_formatted" => format_duration_secs(cosmic_rem).as_str(),
            "overdrive_remaining_secs" => od_secs,
            "overdrive_active" => od_secs > 0.0,
            "overdrive_formatted" => format_duration_secs(od_secs.ceil() as u64).as_str(),
            "harmonic_surge_remaining_secs" => surge_secs,
            "harmonic_surge_active" => surge_secs > 0.0,
            "harmonic_surge_formatted" => format_duration_secs(surge_secs.ceil() as u64).as_str(),
            "comet_active" => comet.is_some(),
            "comet_id" => comet.map_or(0_i64, |c| c.id as i64),
            "comet_reward_key" => comet.map_or("", |c| c.reward.as_key()),
            "comet_progress" => comet.map_or(0.0_f64, |c| f64::from(c.progress)),
            "comet_y_frac" => comet.map_or(0.3_f64, |c| f64::from(c.y_frac)),
            "comet_left_to_right" => comet.is_some_and(|c| c.left_to_right),
            "daily_streak" => i64::from(self.sim.daily_streak()),
            "daily_mastery_stacks" => i64::from(self.sim.daily_mastery_stacks()),
            "daily_mastery_multiplier" => self.sim.daily_mastery_multiplier(),
            "daily_mastery_bonus_pct" => i64::from(self.sim.daily_mastery_stacks().saturating_mul(10)),
            "can_claim_daily_reward" => self.sim.can_claim_daily_reward_at_clock(),
            "bounties_completed_total" => i64::try_from(self.sim.bounties_completed_total()).unwrap_or(i64::MAX),
            "bounty_mastery_bonus_pct" => ((self.sim.bounty_mastery_multiplier() - 1.0) * 100.0).round() as i64,
            "claimable_bounty_count" => i64::from(self.sim.claimable_bounty_count()),
            "active_orb_skin_key" => self.sim.active_orb_skin().as_key(),
            "active_trail_style_key" => self.sim.active_trail_style().as_key(),
            "supporter_pack_owned" => self.sim.supporter_pack_owned(),
            "next_goal_text" => next_goal.as_str(),
            "active_research_count" => self.sim.active_research_count() as i64,
            "max_research_slots" => self.sim.max_research_slots() as i64,
            "completed_research_count" => self.sim.completed_research_count() as i64,
            "total_research_count" => ResearchId::ALL.len() as i64,
            "total_playtime_secs" => self.sim.total_playtime_secs(),
            "bounce_streak" => i64::from(self.sim.bounce_streak()),
            "combo_multiplier" => self.sim.combo_multiplier(),
            "milestone_multiplier" => self.sim.milestone_energy_multiplier(),
            "unlocked_milestone_count" => self.sim.unlocked_milestone_count() as i64,
            "total_milestone_count" => idle_core::MilestoneId::ALL.len() as i64,
            "auto_buyer_owned" => self.sim.auto_buyer_owned(),
            "auto_buyer_enabled" => self.sim.auto_buyer_enabled(),
            "affordable_count" => i64::from(self.sim.affordable_upgrade_count()),
            "run_best_altitude" => self.sim.run_best_altitude(),
            "run_best_altitude_formatted" => format_altitude(self.sim.run_best_altitude()).as_str(),
            "fold_best_altitude" => self.sim.fold_best_altitude(),
            "fold_best_altitude_formatted" => format_altitude(self.sim.fold_best_altitude()).as_str(),
            "zone_index" => zone.index as i64,
            "zone_name" => zone.name,
            "zone_multiplier" => zone.multiplier,
            "next_zone_name" => next_zone.map_or("", |z| z.name),
            "next_zone_altitude" => next_zone.map_or(-1.0, |z| z.min_altitude),
            "next_zone_altitude_formatted" => next_zone_alt_fmt.as_str(),
            "zone_progress_frac" => zone_progress_frac,
            "prestige_progress_frac" => prestige_progress_frac,
            "starlight_shards" => self.sim.starlight_shards() as i64,
            "starlight_shards_formatted" => format_number(self.sim.starlight_shards() as f64).as_str(),
            "prestige_count" => i64::from(self.sim.prestige_count()),
            "lifetime_prestiges" => i64::from(self.sim.lifetime_prestiges()),
            "can_prestige" => self.sim.can_prestige(),
            "pending_prestige_shards" => self.sim.pending_prestige_shards() as i64,
            "pending_prestige_shards_formatted" => format_number(self.sim.pending_prestige_shards() as f64).as_str(),
            "prestige_min_altitude" => idle_core::PRESTIGE_MIN_ALTITUDE,
            "affordable_prestige_count" => i64::from(self.sim.affordable_prestige_count()),
            "unlocked_constellation_count" => self.sim.unlocked_constellation_count() as i64,
            "total_constellation_count" => ConstellationId::ALL.len() as i64,
            "affordable_constellation_count" => i64::from(self.sim.affordable_constellation_count()),
            "affordable_research_count" => i64::from(self.sim.affordable_research_count()),
            "affordable_void_relic_count" => i64::from(self.sim.affordable_void_relic_count()),
            "can_cosmic_fold" => self.sim.can_cosmic_fold(),
            "pending_void_prisms" => self.sim.pending_void_prisms() as i64,
            "pending_void_prisms_formatted" => format_number(self.sim.pending_void_prisms() as f64).as_str(),
            "void_prisms" => self.sim.void_prisms() as i64,
            "void_prisms_formatted" => format_number(self.sim.void_prisms() as f64).as_str(),
            "cosmic_fold_count" => i64::from(self.sim.cosmic_fold_count()),
            "echo_orb_level" => i64::from(self.sim.echo_orb_level()),
            "active_challenge_key" => active_ch.map_or("", ChallengeId::as_key),
            "active_challenge_name" => active_ch.map_or("", ChallengeId::name),
            "active_challenge_target_formatted" => active_ch_target_fmt.as_str(),
            "completed_challenge_count" => self.sim.completed_challenge_count() as i64,
            "total_challenge_count" => ChallengeId::ALL.len() as i64,
            "astral_beacon_stage" => i64::from(beacon_stage),
            "astral_beacon_max_stage" => i64::from(ASTRAL_BEACON_MAX_STAGE),
            "astral_beacon_stage_name" => astral_beacon_stage_name(beacon_stage),
            "astral_beacon_next_cost_formatted" => beacon_next_cost_fmt.as_str(),
            "can_build_astral_beacon" => self.sim.can_build_astral_beacon(),
            "astral_beacon_complete" => self.sim.astral_beacon_complete(),
            "perfect_bounces_total" => i64::try_from(self.sim.perfect_bounces_total()).unwrap_or(i64::MAX),
            "total_rings_collected" => i64::try_from(self.sim.total_rings_collected()).unwrap_or(i64::MAX),
            "total_store_notifications" => i64::from(
                self.sim.affordable_upgrade_count()
                    + self.sim.affordable_prestige_count()
                    + self.sim.affordable_constellation_count()
                    + self.sim.affordable_void_relic_count()
                    + self.sim.affordable_research_count()
                    + self.sim.claimable_bounty_count()
                    + u32::from(self.sim.can_prestige())
                    + u32::from(self.sim.can_cosmic_fold())
                    + u32::from(self.sim.can_build_astral_beacon())
                    + u32::from(self.sim.can_claim_daily_reward_at_clock()),
            ),
        }
    }

    /// Returns UI snapshot dictionaries for all run upgrades (`x1` mode).
    #[func]
    pub fn get_upgrades(&self) -> Array<VarDictionary> {
        self.get_upgrades_for_bulk(1)
    }

    /// Returns UI snapshot dictionaries for all run upgrades quoted for `mode` (`1`, `10`, or `0` = MAX).
    #[func]
    pub fn get_upgrades_for_bulk(&self, mode: i64) -> Array<VarDictionary> {
        self.sim
            .upgrades_for_bulk(BulkMode::from_i64(mode))
            .iter()
            .map(upgrade_to_dict)
            .collect()
    }

    /// Returns UI snapshot dictionaries for all permanent prestige upgrades in canonical order.
    #[func]
    pub fn get_prestige_upgrades(&self) -> Array<VarDictionary> {
        self.sim
            .prestige_upgrades()
            .iter()
            .map(prestige_upgrade_to_dict)
            .collect()
    }

    /// Returns UI snapshot dictionaries for all 10 permanent achievement milestones.
    #[func]
    pub fn get_milestones(&self) -> Array<VarDictionary> {
        self.sim
            .milestones()
            .iter()
            .map(milestone_to_dict)
            .collect()
    }

    /// Returns floating Sky Rings and whether each has been collected on the current arc.
    #[func]
    pub fn get_sky_rings(&self) -> Array<VarDictionary> {
        self.sim.sky_rings().iter().map(sky_ring_to_dict).collect()
    }

    /// Updates wall-clock Cosmic Event and completes any finished real-time Research Lab projects.
    #[func]
    pub fn tick_clock(&mut self, now_unix_secs: i64) -> Array<VarDictionary> {
        let ts = u64::try_from(now_unix_secs.max(0)).unwrap_or(0);
        self.sim
            .tick_clock(ts)
            .iter()
            .map(research_complete_to_dict)
            .collect()
    }

    /// Starts a real-time Research Lab project by key if affordable and a Lab slot is available.
    #[func]
    pub fn start_research(&mut self, key: GString, now_unix_secs: i64) -> bool {
        let Some(id) = ResearchId::from_key(&key.to_string()) else {
            return false;
        };
        let ts = u64::try_from(now_unix_secs.max(0)).unwrap_or(0);
        self.sim.start_research(id, ts)
    }

    /// Returns UI snapshot dictionaries for all 10 real-time Research Lab projects.
    #[func]
    pub fn get_research_projects(&self, now_unix_secs: i64) -> Array<VarDictionary> {
        let ts = u64::try_from(now_unix_secs.max(0)).unwrap_or(0);
        self.sim
            .research_projects(ts)
            .iter()
            .map(research_view_to_dict)
            .collect()
    }

    /// Collects the active Starlight Comet (if present) without spending Pulse Charge.
    #[func]
    pub fn collect_comet(&mut self) -> VarDictionary {
        match self.sim.collect_comet() {
            Some(ev) => vdict! {
                "collected" => true,
                "reward_key" => ev.reward.as_key(),
                "energy_gained" => ev.energy_gained,
                "surge_secs_added" => ev.surge_secs_added,
                "research_secs_reduced" => ev.research_secs_reduced as i64,
                "label" => ev.label.as_str(),
            },
            None => vdict! {
                "collected" => false,
                "reward_key" => "",
                "energy_gained" => 0.0_f64,
                "surge_secs_added" => 0.0_f64,
                "research_secs_reduced" => 0_i64,
                "label" => "",
            },
        }
    }

    /// Returns the 7-day Daily Resonance check-in streak status for `now_unix_secs`.
    #[func]
    pub fn get_daily_status(&self, now_unix_secs: i64) -> VarDictionary {
        let ts = u64::try_from(now_unix_secs.max(0)).unwrap_or(0);
        let st = self.sim.daily_status(ts);
        vdict! {
            "streak_day" => i64::from(st.streak_day),
            "next_day" => i64::from(st.next_day),
            "can_claim" => st.can_claim,
            "seconds_until_next" => st.seconds_until_next as i64,
            "next_formatted" => st.next_formatted.as_str(),
            "mastery_stacks" => i64::from(st.mastery_stacks),
            "max_mastery_stacks" => i64::from(st.max_mastery_stacks),
            "mastery_bonus_pct" => i64::from(st.mastery_bonus_pct),
            "next_reward_preview" => st.next_reward_preview.as_str(),
        }
    }

    /// Claims today's Daily Resonance check-in gift if available.
    #[func]
    pub fn claim_daily_reward(&mut self, now_unix_secs: i64) -> VarDictionary {
        let ts = u64::try_from(now_unix_secs.max(0)).unwrap_or(0);
        let rep = self.sim.claim_daily_reward(ts);
        vdict! {
            "claimed" => rep.claimed,
            "day_number" => i64::from(rep.day_number),
            "energy_gained" => rep.energy_gained,
            "energy_formatted" => format_number(rep.energy_gained).as_str(),
            "overdrive_secs_added" => rep.overdrive_secs_added,
            "shards_gained" => rep.shards_gained as i64,
            "mastery_stacks_after" => i64::from(rep.mastery_stacks_after),
            "summary" => rep.summary.as_str(),
        }
    }

    /// Returns UI snapshot dictionaries for all 3 active Cosmic Bounties.
    #[func]
    pub fn get_bounties(&self) -> Array<VarDictionary> {
        self.sim
            .bounties()
            .iter()
            .map(bounty_view_to_dict)
            .collect()
    }

    /// Claims a completed Cosmic Bounty at `slot` and rolls a fresh contract.
    #[func]
    pub fn claim_bounty(&mut self, slot: i64) -> VarDictionary {
        if slot < 0 {
            return vdict! { "claimed" => false };
        }
        let rep = self.sim.claim_bounty(slot as usize);
        vdict! {
            "claimed" => rep.claimed,
            "slot" => rep.slot as i64,
            "energy_gained" => rep.energy_gained,
            "energy_formatted" => format_number(rep.energy_gained).as_str(),
            "bonus_research_secs" => rep.bonus_research_secs as i64,
            "bonus_overdrive_secs" => rep.bonus_overdrive_secs,
            "bounties_completed_total" => i64::try_from(rep.bounties_completed_total).unwrap_or(i64::MAX),
            "summary" => rep.summary.as_str(),
        }
    }

    /// Returns UI snapshot dictionaries for all 6 unlockable Orb Skins.
    #[func]
    pub fn get_orb_skins(&self) -> Array<VarDictionary> {
        self.sim.orb_skins().iter().map(orb_skin_to_dict).collect()
    }

    /// Equips an unlocked Orb Skin by `key`.
    #[func]
    pub fn equip_orb_skin(&mut self, key: GString) -> bool {
        let Some(id) = OrbSkinId::from_key(&key.to_string()) else {
            return false;
        };
        self.sim.equip_orb_skin(id)
    }

    /// Returns UI snapshot dictionaries for all 4 unlockable Harmonic Trail Styles.
    #[func]
    pub fn get_trail_styles(&self) -> Array<VarDictionary> {
        self.sim
            .trail_styles()
            .iter()
            .map(trail_style_to_dict)
            .collect()
    }

    /// Equips an unlocked Harmonic Trail Style by `key`.
    #[func]
    pub fn equip_trail_style(&mut self, key: GString) -> bool {
        let Some(id) = TrailStyleId::from_key(&key.to_string()) else {
            return false;
        };
        self.sim.equip_trail_style(id)
    }

    /// Sets the one-time Cosmic Supporter Pack entitlement (grants +1 Lab slot, 24h 2x offline, all skins/trails).
    #[func]
    pub fn set_supporter_pack_owned(&mut self, owned: bool) {
        self.sim.set_supporter_pack_owned(owned);
    }

    /// Activates or extends `+50% Overdrive Energy` boost (e.g. 7200s = 2h).
    #[func]
    pub fn activate_overdrive(&mut self, duration_secs: f64) {
        self.sim.activate_overdrive(duration_secs);
    }

    /// Doubles the most recently claimed offline earnings once (rewarded-ad / Cosmic Pass hook).
    #[func]
    pub fn claim_offline_double_bonus(&mut self) -> f64 {
        self.sim.claim_offline_double_bonus()
    }

    /// Returns UI snapshot dictionaries for all 6 permanent Starlight Constellations.
    #[func]
    pub fn get_constellations(&self) -> Array<VarDictionary> {
        self.sim
            .constellations()
            .iter()
            .map(constellation_to_dict)
            .collect()
    }

    /// Permanently unlocks a Starlight Constellation by `key` using Starlight Shards.
    #[func]
    pub fn buy_constellation(&mut self, key: GString) -> bool {
        let Some(id) = ConstellationId::from_key(&key.to_string()) else {
            return false;
        };
        self.sim.buy_constellation(id)
    }

    /// Attempts to purchase one level of the permanent prestige upgrade identified by `key`.
    #[func]
    pub fn buy_prestige_upgrade(&mut self, key: GString) -> bool {
        let Some(id) = PrestigeUpgradeId::from_key(&key.to_string()) else {
            return false;
        };
        self.sim.buy_prestige_upgrade(id)
    }

    /// Performs a Horizon Shift prestige and returns the Starlight Shards awarded.
    #[func]
    pub fn trigger_prestige(&mut self) -> i64 {
        self.sim.prestige() as i64
    }

    /// Performs a 2nd-layer Cosmic Fold prestige (`1Mm+`) and returns the Void Prisms awarded.
    #[func]
    pub fn trigger_cosmic_fold(&mut self) -> i64 {
        self.sim.cosmic_fold() as i64
    }

    /// Returns UI snapshot dictionaries for all 4 Void Prism Relics.
    #[func]
    pub fn get_void_relics(&self) -> Array<VarDictionary> {
        self.sim
            .void_relics()
            .iter()
            .map(void_relic_to_dict)
            .collect()
    }

    /// Attempts to purchase one level of a Void Prism Relic by `key`.
    #[func]
    pub fn buy_void_relic(&mut self, key: GString) -> bool {
        let Some(id) = VoidRelicId::from_key(&key.to_string()) else {
            return false;
        };
        self.sim.buy_void_relic(id)
    }

    /// Returns UI snapshot dictionaries for all 6 Cosmic Challenges.
    #[func]
    pub fn get_challenges(&self) -> Array<VarDictionary> {
        self.sim
            .challenges()
            .iter()
            .map(challenge_view_to_dict)
            .collect()
    }

    /// Starts a Cosmic Challenge by `key` (resets current run while keeping permanent meta).
    #[func]
    pub fn start_challenge(&mut self, key: GString) -> bool {
        let Some(id) = ChallengeId::from_key(&key.to_string()) else {
            return false;
        };
        self.sim.start_challenge(id);
        true
    }

    /// Exits the active Cosmic Challenge immediately, restoring normal rules.
    #[func]
    pub fn exit_challenge(&mut self) {
        self.sim.exit_challenge();
    }

    /// Builds the next stage of the 5-stage Astral Beacon monument if affordable.
    #[func]
    pub fn build_astral_beacon_stage(&mut self) -> bool {
        self.sim.build_astral_beacon_stage()
    }

    /// Serializes the current simulation state to versioned JSON.
    #[func]
    pub fn save_json(&self) -> GString {
        GString::from(&self.sim.to_save_json().unwrap_or_default())
    }

    /// Serializes simulation state stamped with current Unix timestamp (seconds) for offline earnings.
    #[func]
    pub fn save_json_at(&self, now_unix_secs: i64) -> GString {
        let ts = u64::try_from(now_unix_secs.max(0)).unwrap_or(0);
        GString::from(&self.sim.to_save_json_at(ts).unwrap_or_default())
    }

    /// Computes and awards offline idle earnings since the loaded save timestamp.
    #[func]
    pub fn claim_offline_earnings(&mut self, now_unix_secs: i64) -> VarDictionary {
        let ts = u64::try_from(now_unix_secs.max(0)).unwrap_or(0);
        let report = self.sim.claim_offline_earnings(ts);
        vdict! {
            "elapsed_secs" => report.elapsed_secs as i64,
            "energy_gained" => report.energy_gained,
            "energy_formatted" => format_number(report.energy_gained).as_str(),
        }
    }

    /// Restores simulation state from versioned JSON; returns `false` on error without mutating state.
    #[func]
    pub fn load_json(&mut self, json: GString) -> bool {
        match Simulation::from_save_json(&json.to_string()) {
            Ok(sim) => {
                self.sim = sim;
                true
            }
            Err(_) => false,
        }
    }

    /// Restores simulation state from versioned JSON, or resets to default if invalid.
    #[func]
    pub fn load_or_default_json(&mut self, json: GString) {
        self.sim = Simulation::load_or_default(&json.to_string());
    }

    /// Resets the simulation back to its initial state.
    #[func]
    pub fn reset_sim(&mut self) {
        self.sim.reset();
    }

    /// Formats an arbitrary energy value using `idle_core::format_number`.
    #[func]
    pub fn format_energy(&self, value: f64) -> GString {
        GString::from(&format_number(value))
    }

    /// Formats an altitude in meters using `idle_core::format_altitude`.
    #[func]
    pub fn format_altitude(&self, meters: f64) -> GString {
        GString::from(&format_altitude(meters))
    }
}

fn landing_to_dict(landing: &LandingEvent) -> VarDictionary {
    vdict! {
        "peak_altitude" => landing.peak_altitude,
        "peak_formatted" => format_altitude(landing.peak_altitude).as_str(),
        "energy_gained" => landing.energy_gained,
        "energy_label" => format_gain_label(landing.energy_gained).as_str(),
        "used_trampoline" => landing.used_trampoline,
        "impact_speed" => landing.impact_speed,
        "meteor_multiplier" => landing.meteor_multiplier,
        "capacitor_boost_pct" => i64::from(landing.capacitor_boost_pct),
    }
}

fn zone_unlock_to_dict(zone: &ZoneUnlockEvent) -> VarDictionary {
    vdict! {
        "zone_index" => zone.zone_index as i64,
        "zone_name" => zone.zone_name,
        "multiplier" => zone.multiplier,
    }
}

fn ring_event_to_dict(ring: &RingCollectEvent) -> VarDictionary {
    vdict! {
        "ring_index" => ring.ring_index as i64,
        "altitude" => ring.altitude,
        "energy_gained" => ring.energy_gained,
        "energy_label" => format_gain_label(ring.energy_gained).as_str(),
        "charge_refilled" => ring.charge_refilled,
        "is_prism" => ring.is_prism,
    }
}

fn updraft_event_to_dict(u: &UpdraftEvent) -> VarDictionary {
    vdict! {
        "band_index" => u.band_index as i64,
        "altitude" => u.altitude,
        "energy_gained" => u.energy_gained,
        "energy_label" => format_gain_label(u.energy_gained).as_str(),
    }
}

fn comet_collect_to_dict(ev: &CometCollectEvent) -> VarDictionary {
    vdict! {
        "collected" => true,
        "reward_key" => ev.reward.as_key(),
        "energy_gained" => ev.energy_gained,
        "surge_secs_added" => ev.surge_secs_added,
        "research_secs_reduced" => ev.research_secs_reduced as i64,
        "label" => ev.label.as_str(),
    }
}

fn constellation_to_dict(c: &ConstellationView) -> VarDictionary {
    vdict! {
        "key" => c.key,
        "name" => c.name,
        "subtitle" => c.subtitle,
        "description" => c.description,
        "cost_shards" => c.cost_shards as i64,
        "cost_formatted" => c.cost_formatted.as_str(),
        "unlocked" => c.unlocked,
        "can_afford" => c.can_afford,
    }
}

fn sky_ring_to_dict(ring: &SkyRingView) -> VarDictionary {
    vdict! {
        "index" => ring.index as i64,
        "altitude" => ring.altitude,
        "collected" => ring.collected,
        "is_prism" => ring.is_prism,
    }
}

fn milestone_unlock_to_dict(m: &MilestoneUnlockEvent) -> VarDictionary {
    vdict! {
        "key" => m.id.as_key(),
        "name" => m.name,
        "bonus_pct" => i64::from(m.bonus_pct),
    }
}

fn milestone_to_dict(m: &MilestoneView) -> VarDictionary {
    vdict! {
        "key" => m.key,
        "name" => m.name,
        "description" => m.description,
        "bonus_label" => m.bonus_label.as_str(),
        "progress_label" => m.progress_label.as_str(),
        "progress_frac" => m.progress_frac,
        "unlocked" => m.unlocked,
    }
}

fn research_complete_to_dict(ev: &ResearchCompleteEvent) -> VarDictionary {
    vdict! {
        "key" => ev.id.as_key(),
        "name" => ev.name,
    }
}

fn research_view_to_dict(r: &ResearchView) -> VarDictionary {
    vdict! {
        "key" => r.key,
        "name" => r.name,
        "description" => r.description,
        "cost_energy" => r.cost_energy,
        "cost_formatted" => r.cost_formatted.as_str(),
        "duration_formatted" => r.duration_formatted.as_str(),
        "remaining_secs" => r.remaining_secs as i64,
        "remaining_formatted" => r.remaining_formatted.as_str(),
        "progress_frac" => r.progress_frac,
        "status" => r.status,
        "can_start" => r.can_start,
    }
}

fn peak_to_dict(peak: &PeakEvent) -> VarDictionary {
    vdict! {
        "altitude" => peak.altitude,
        "altitude_formatted" => format_altitude(peak.altitude).as_str(),
        "is_new_record" => peak.is_new_record,
    }
}

fn pulse_to_dict(pulse: &PulseEvent) -> VarDictionary {
    vdict! {
        "altitude" => pulse.altitude,
        "energy_gained" => pulse.energy_gained,
        "energy_label" => format_gain_label(pulse.energy_gained).as_str(),
        "is_auto" => pulse.is_auto,
        "is_perfect" => pulse.is_perfect,
        "charge_remaining" => pulse.charge_remaining,
        "succeeded" => pulse.succeeded,
    }
}

fn upgrade_to_dict(upgrade: &UpgradeView) -> VarDictionary {
    vdict! {
        "key" => upgrade.key,
        "name" => upgrade.name,
        "description" => upgrade.description,
        "level" => i64::from(upgrade.level),
        "max_level" => upgrade.max_level.map_or(-1, i64::from),
        "cost" => upgrade.cost,
        "cost_formatted" => upgrade.cost_formatted.as_str(),
        "bulk_count" => i64::from(upgrade.bulk_count),
        "effect_label" => upgrade.effect_label.as_str(),
        "can_afford" => upgrade.can_afford,
        "is_maxed" => upgrade.is_maxed,
        "is_unlock" => upgrade.is_unlock,
    }
}

fn prestige_upgrade_to_dict(upgrade: &PrestigeUpgradeView) -> VarDictionary {
    vdict! {
        "key" => upgrade.key,
        "name" => upgrade.name,
        "description" => upgrade.description,
        "level" => i64::from(upgrade.level),
        "max_level" => upgrade.max_level.map_or(-1, i64::from),
        "cost_shards" => upgrade.cost_shards as i64,
        "cost_formatted" => upgrade.cost_formatted.as_str(),
        "effect_label" => upgrade.effect_label.as_str(),
        "can_afford" => upgrade.can_afford,
        "is_maxed" => upgrade.is_maxed,
    }
}

fn void_relic_to_dict(relic: &VoidRelicView) -> VarDictionary {
    vdict! {
        "key" => relic.key,
        "name" => relic.name,
        "description" => relic.description,
        "level" => i64::from(relic.level),
        "max_level" => relic.max_level.map_or(-1, i64::from),
        "cost_prisms" => relic.cost_prisms as i64,
        "cost_formatted" => relic.cost_formatted.as_str(),
        "effect_label" => relic.effect_label.as_str(),
        "can_afford" => relic.can_afford,
        "is_maxed" => relic.is_maxed,
    }
}

fn bounty_ready_to_dict(ev: &BountyReadyEvent) -> VarDictionary {
    vdict! {
        "slot" => ev.slot as i64,
        "title" => ev.title.as_str(),
    }
}

fn bounty_view_to_dict(b: &BountyView) -> VarDictionary {
    vdict! {
        "slot" => b.slot as i64,
        "kind_key" => b.kind_key,
        "title" => b.title.as_str(),
        "progress_label" => b.progress_label.as_str(),
        "progress_frac" => b.progress_frac,
        "is_complete" => b.is_complete,
        "reward_preview" => b.reward_preview.as_str(),
    }
}

fn orb_skin_to_dict(s: &OrbSkinView) -> VarDictionary {
    vdict! {
        "key" => s.key,
        "name" => s.name,
        "unlock_hint" => s.unlock_hint,
        "unlocked" => s.unlocked,
        "equipped" => s.equipped,
    }
}

fn trail_style_to_dict(t: &TrailStyleView) -> VarDictionary {
    vdict! {
        "key" => t.key,
        "name" => t.name,
        "unlock_hint" => t.unlock_hint,
        "unlocked" => t.unlocked,
        "equipped" => t.equipped,
    }
}

fn challenge_complete_to_dict(ev: &ChallengeCompleteEvent) -> VarDictionary {
    vdict! {
        "key" => ev.id.as_key(),
        "name" => ev.name,
        "bonus_pct" => i64::from(ev.bonus_pct),
    }
}

fn challenge_view_to_dict(c: &ChallengeView) -> VarDictionary {
    vdict! {
        "key" => c.key,
        "name" => c.name,
        "description" => c.description,
        "target_formatted" => c.target_formatted.as_str(),
        "reward_label" => c.reward_label.as_str(),
        "completed" => c.completed,
        "active" => c.active,
    }
}

/// Formats an energy gain magnitude without a leading `+`.
pub fn format_gain(value: f64) -> String {
    if !value.is_finite() || value <= 0.0 || value >= 10.0 {
        return format_number(value);
    }

    let tenths = (value * 10.0).round() as u32;
    if tenths >= 100 {
        return format_number(value);
    }
    if !tenths.is_multiple_of(10) {
        return format!("{:.1}", f64::from(tenths) / 10.0);
    }
    format!("{}", tenths / 10)
}

/// Formats an energy gain popup label with a leading `+` (e.g. `+1`, `+2.5`, `+1.25K`).
pub fn format_gain_label(value: f64) -> String {
    format!("+{}", format_gain(value))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_gain_label_formats_whole_fractional_and_scaled_values() {
        assert_eq!(format_gain_label(1.0), "+1");
        assert_eq!(format_gain_label(2.5), "+2.5");
        assert_eq!(format_gain_label(9.96), "+10");
        assert_eq!(format_gain_label(10.0), "+10");
        assert_eq!(format_gain_label(1250.0), "+1.25K");
        assert_eq!(format_gain_label(0.0), "+0");
    }
}
