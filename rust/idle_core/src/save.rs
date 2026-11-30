//! Versioned JSON save/load schema and validation (v5 with seamless v4 migration).

use serde::{Deserialize, Serialize};

use crate::bounties::ActiveBounty;
use crate::cosmetics::{OrbSkinId, TrailStyleId};
use crate::economy::FlightCore;
use crate::endgame::ChallengeId;
use crate::physics::ChamberMode;
use crate::research::ActiveResearch;

/// Current save schema version.
pub const SAVE_VERSION: u32 = 5;
/// Previous save schema version supported for automatic migration.
pub const MIN_SUPPORTED_SAVE_VERSION: u32 = 4;

/// Versioned snapshot of persistent simulation state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SaveData {
    pub version: u32,
    pub chamber_mode: ChamberMode,
    pub energy: f64,
    pub total_energy: f64,
    pub total_bounces: u64,
    pub best_altitude: f64,
    pub run_best_altitude: f64,
    pub run_total_energy: f64,
    pub trampoline: u32,
    pub tap_thrust: u32,
    pub pulse_charge: u32,
    pub impact_value: u32,
    pub auto_pulse: u32,
    pub booster_rocket: u32,
    #[serde(default)]
    pub stage_two_booster: u32,
    #[serde(default)]
    pub orbital_drones: u32,
    #[serde(default)]
    pub kinetic_capacitor: u32,
    #[serde(default)]
    pub stage_three_warp: u32,
    pub starlight_shards: u64,
    pub prestige_count: u32,
    pub warp_thrust: u32,
    pub starlight_yield: u32,
    pub hyper_core: u32,
    pub meteor_mastery: u32,
    #[serde(default)]
    pub auto_buyer: u32,
    #[serde(default)]
    pub ring_resonance: u32,
    #[serde(default)]
    pub auto_buyer_enabled: bool,
    #[serde(default)]
    pub active_core: FlightCore,
    #[serde(default)]
    pub perfect_bounces_total: u64,
    #[serde(default)]
    pub total_rings_collected: u64,
    #[serde(default)]
    pub best_streak: u32,
    #[serde(default)]
    pub best_meteor_mult: f64,
    #[serde(default)]
    pub unlocked_milestones: Vec<String>,
    #[serde(default)]
    pub unlocked_constellations: Vec<String>,
    #[serde(default)]
    pub completed_research: Vec<String>,
    #[serde(default)]
    pub active_research: Vec<ActiveResearch>,
    #[serde(default)]
    pub void_prisms: u64,
    #[serde(default)]
    pub cosmic_fold_count: u32,
    #[serde(default)]
    pub echo_orb: u32,
    #[serde(default)]
    pub chrono_lab: u32,
    #[serde(default)]
    pub infinite_streak: u32,
    #[serde(default)]
    pub astral_headstart: u32,
    #[serde(default)]
    pub active_challenge: Option<ChallengeId>,
    #[serde(default)]
    pub completed_challenges: Vec<String>,
    #[serde(default)]
    pub astral_beacon_stage: u32,
    #[serde(default)]
    pub overdrive_remaining_secs: f64,
    #[serde(default)]
    pub harmonic_surge_remaining_secs: f64,
    #[serde(default)]
    pub fold_best_altitude: f64,
    #[serde(default)]
    pub lifetime_bounces: u64,
    #[serde(default)]
    pub lifetime_prestiges: u32,
    #[serde(default)]
    pub daily_streak: u32,
    #[serde(default)]
    pub last_daily_claim_day: u64,
    #[serde(default)]
    pub daily_mastery_stacks: u32,
    #[serde(default)]
    pub active_bounties: Vec<ActiveBounty>,
    #[serde(default)]
    pub bounties_completed_total: u64,
    #[serde(default)]
    pub active_orb_skin: OrbSkinId,
    #[serde(default)]
    pub active_trail_style: TrailStyleId,
    #[serde(default)]
    pub supporter_pack_owned: bool,
    #[serde(default)]
    pub total_playtime_secs: f64,
    #[serde(default)]
    pub last_saved_unix_secs: u64,
    #[serde(default)]
    pub last_eps_snapshot: f64,
}

impl SaveData {
    /// Serializes this save payload to compact JSON.
    pub fn to_json(&self) -> Result<String, String> {
        serde_json::to_string(self).map_err(|err| format!("Failed to serialize save data: {err}"))
    }

    /// Parses JSON, migrates v4 -> v5 seamlessly, rejects older/future versions, and sanitizes values.
    pub fn from_json(json: &str) -> Result<Self, String> {
        let mut data: SaveData =
            serde_json::from_str(json).map_err(|err| format!("Invalid save JSON: {err}"))?;
        if data.version < MIN_SUPPORTED_SAVE_VERSION || data.version > SAVE_VERSION {
            return Err(format!("Unsupported save version: {}", data.version));
        }
        data.version = SAVE_VERSION;
        data.sanitize();
        Ok(data)
    }

    fn sanitize(&mut self) {
        self.energy = sanitize_non_negative_f64(self.energy);
        self.run_total_energy = sanitize_non_negative_f64(self.run_total_energy).max(self.energy);
        self.total_energy = sanitize_non_negative_f64(self.total_energy).max(self.run_total_energy);
        self.run_best_altitude = sanitize_non_negative_f64(self.run_best_altitude);
        self.best_altitude =
            sanitize_non_negative_f64(self.best_altitude).max(self.run_best_altitude);
        self.fold_best_altitude = sanitize_non_negative_f64(self.fold_best_altitude);
        if self.fold_best_altitude == 0.0 {
            self.fold_best_altitude = if self.cosmic_fold_count == 0 {
                self.best_altitude
            } else {
                self.run_best_altitude
            };
        }
        self.fold_best_altitude = self.fold_best_altitude.max(self.run_best_altitude);
        self.lifetime_bounces = self.lifetime_bounces.max(self.total_bounces);
        self.lifetime_prestiges = self.lifetime_prestiges.max(self.prestige_count);
        self.best_meteor_mult = sanitize_non_negative_f64(self.best_meteor_mult).max(1.0);
        self.overdrive_remaining_secs = sanitize_non_negative_f64(self.overdrive_remaining_secs)
            .min(crate::research::MAX_OVERDRIVE_SECS);
        self.harmonic_surge_remaining_secs =
            sanitize_non_negative_f64(self.harmonic_surge_remaining_secs)
                .min(crate::research::MAX_HARMONIC_SURGE_SECS);
        self.daily_streak = self.daily_streak.min(7);
        self.daily_mastery_stacks = self
            .daily_mastery_stacks
            .min(crate::research::MAX_DAILY_MASTERY_STACKS);
        self.active_bounties
            .retain(|b| b.target.is_finite() && b.target > 0.0);
        for b in &mut self.active_bounties {
            b.progress = sanitize_non_negative_f64(b.progress);
        }
        self.active_bounties
            .truncate(crate::bounties::ACTIVE_BOUNTY_SLOTS);
        self.total_playtime_secs = sanitize_non_negative_f64(self.total_playtime_secs);
        self.last_eps_snapshot = sanitize_non_negative_f64(self.last_eps_snapshot);
        self.auto_buyer = self.auto_buyer.min(1);
        self.astral_headstart = self.astral_headstart.min(1);
        self.astral_beacon_stage = self
            .astral_beacon_stage
            .min(crate::endgame::ASTRAL_BEACON_MAX_STAGE);
        if self.auto_buyer == 0 {
            self.auto_buyer_enabled = false;
        }
    }
}

fn sanitize_non_negative_f64(value: f64) -> f64 {
    if value.is_finite() && value > 0.0 {
        value
    } else {
        0.0
    }
}
