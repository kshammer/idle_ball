//! Sky-climb upgrade definitions, balanced idle scaling, sky zones, prestige upgrades,
//! swappable Flight Cores, milestones, bulk buy, and rolling EPS tracking.

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};

use crate::format::{format_altitude, format_number};
use crate::physics::peak_altitude_for_launch_speed;

/// Initial per-bounce Charge capacity before `PulseCharge`, `HyperCore`, and `FlightCore::Pulse`.
pub const BASE_MAX_CHARGE: u32 = 4;

/// Minimum current-run peak altitude (meters) required to perform a Horizon Shift prestige (`2.5km`).
pub const PRESTIGE_MIN_ALTITUDE: f64 = 2_500.0;

/// Altitude (meters) at which Stage-2 Ignition automatically fires once per climb arc.
pub const STAGE_TWO_TRIGGER_ALTITUDE: f64 = 250.0;

/// Altitude (meters) at which Stage-3 Warp Core automatically fires once per climb arc.
pub const STAGE_THREE_TRIGGER_ALTITUDE: f64 = 10_000.0;

/// Minimum offline duration (seconds) before awarding Welcome Back offline earnings.
pub const OFFLINE_MIN_SECS: u64 = 30;
/// Maximum offline duration (seconds) credited per session (8 hours).
pub const OFFLINE_MAX_SECS: u64 = 8 * 3600;

const EPS_WINDOW_SECS: f64 = 20.0;
const MAX_BULK_PURCHASE: u32 = 500;

/// Swappable Flight Core allowing players to specialize their build anytime in the Store.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FlightCore {
    /// Active play: +1 bonus max Charge & +25% Perfect Bounce Energy.
    #[default]
    Pulse,
    /// Idle play: +65% Orbital Harvester output & +35% Offline Earnings.
    Harvester,
    /// Rocket & Slam play: +35% Booster/Stage-2/Stage-3 thrust & +40% Meteor Re-Entry Slam bonus.
    Slam,
}

impl FlightCore {
    pub const ALL: [FlightCore; 3] = [FlightCore::Pulse, FlightCore::Harvester, FlightCore::Slam];

    pub fn as_key(self) -> &'static str {
        match self {
            FlightCore::Pulse => "pulse",
            FlightCore::Harvester => "harvester",
            FlightCore::Slam => "slam",
        }
    }

    pub fn from_key(key: &str) -> Option<FlightCore> {
        match key {
            "pulse" => Some(FlightCore::Pulse),
            "harvester" => Some(FlightCore::Harvester),
            "slam" => Some(FlightCore::Slam),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            FlightCore::Pulse => "Pulse Core",
            FlightCore::Harvester => "Harvester Core",
            FlightCore::Slam => "Slam Core",
        }
    }

    pub fn summary(self) -> &'static str {
        match self {
            FlightCore::Pulse => "+1 Charge • +25% Perfect Energy",
            FlightCore::Harvester => "+65% Drones • +35% Offline",
            FlightCore::Slam => "+35% Rocket Thrust • +40% Slam",
        }
    }

    pub fn bonus_charge(self) -> u32 {
        match self {
            FlightCore::Pulse => 1,
            FlightCore::Harvester | FlightCore::Slam => 0,
        }
    }

    pub fn perfect_energy_mult(self) -> f64 {
        match self {
            FlightCore::Pulse => 1.25,
            FlightCore::Harvester | FlightCore::Slam => 1.0,
        }
    }

    pub fn drone_mult(self) -> f64 {
        match self {
            FlightCore::Harvester => 1.65,
            FlightCore::Pulse | FlightCore::Slam => 1.0,
        }
    }

    pub fn offline_mult(self) -> f64 {
        match self {
            FlightCore::Harvester => 1.35,
            FlightCore::Pulse | FlightCore::Slam => 1.0,
        }
    }

    pub fn rocket_thrust_mult(self) -> f64 {
        match self {
            FlightCore::Slam => 1.35,
            FlightCore::Pulse | FlightCore::Harvester => 1.0,
        }
    }

    pub fn meteor_bonus_mult(self) -> f64 {
        match self {
            FlightCore::Slam => 1.40,
            FlightCore::Pulse | FlightCore::Harvester => 1.0,
        }
    }
}

/// Altitude milestone band granting a permanent energy multiplier when unlocked.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SkyZone {
    pub index: usize,
    pub min_altitude: f64,
    pub name: &'static str,
    pub multiplier: f64,
}

/// Ordered progression of sky altitude zones.
pub const SKY_ZONES: [SkyZone; 9] = [
    SkyZone {
        index: 0,
        min_altitude: 0.0,
        name: "Neon Grid",
        multiplier: 1.0,
    },
    SkyZone {
        index: 1,
        min_altitude: 50.0,
        name: "Sunset Cloudline",
        multiplier: 1.4,
    },
    SkyZone {
        index: 2,
        min_altitude: 250.0,
        name: "Violet Stratosphere",
        multiplier: 2.2,
    },
    SkyZone {
        index: 3,
        min_altitude: 1_000.0,
        name: "Low Synth Orbit",
        multiplier: 4.0,
    },
    SkyZone {
        index: 4,
        min_altitude: 10_000.0,
        name: "Lunar Horizon",
        multiplier: 9.0,
    },
    SkyZone {
        index: 5,
        min_altitude: 100_000.0,
        name: "Deep Nebula",
        multiplier: 22.0,
    },
    SkyZone {
        index: 6,
        min_altitude: 1_000_000.0,
        name: "Solar Drift",
        multiplier: 60.0,
    },
    SkyZone {
        index: 7,
        min_altitude: 100_000_000.0,
        name: "Astral Warp",
        multiplier: 180.0,
    },
    SkyZone {
        index: 8,
        min_altitude: 10_000_000_000.0,
        name: "Infinite Vapor",
        multiplier: 600.0,
    },
];

/// Returns the highest `SkyZone` whose `min_altitude` has been reached by `best_altitude`.
pub fn sky_zone_for_altitude(best_altitude: f64) -> SkyZone {
    if !best_altitude.is_finite() || best_altitude < 0.0 {
        return SKY_ZONES[0];
    }
    SKY_ZONES
        .iter()
        .rev()
        .find(|zone| best_altitude >= zone.min_altitude)
        .copied()
        .unwrap_or(SKY_ZONES[0])
}

/// Returns the next `SkyZone` above `zone_index`, if one exists.
pub fn next_sky_zone(zone_index: usize) -> Option<SkyZone> {
    SKY_ZONES.get(zone_index.saturating_add(1)).copied()
}

/// Bulk purchase mode (`1` = x1, `10` = x10, `0` = MAX).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BulkMode {
    One,
    Ten,
    Max,
}

impl BulkMode {
    pub fn from_i64(mode: i64) -> Self {
        match mode {
            0 => BulkMode::Max,
            10 => BulkMode::Ten,
            _ => BulkMode::One,
        }
    }
}

/// Identifiers for all SkyClimb run upgrades (early, mid, and late-game orbital tiers).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum UpgradeId {
    Trampoline,
    TapThrust,
    PulseCharge,
    ImpactValue,
    AutoPulse,
    BoosterRocket,
    OrbitalDrones,
    StageTwoBooster,
    KineticCapacitor,
    StageThreeWarp,
}

impl UpgradeId {
    /// Ordered list of all SkyClimb run upgrades.
    pub const ALL: [UpgradeId; 10] = [
        UpgradeId::Trampoline,
        UpgradeId::TapThrust,
        UpgradeId::PulseCharge,
        UpgradeId::ImpactValue,
        UpgradeId::AutoPulse,
        UpgradeId::BoosterRocket,
        UpgradeId::OrbitalDrones,
        UpgradeId::StageTwoBooster,
        UpgradeId::KineticCapacitor,
        UpgradeId::StageThreeWarp,
    ];

    /// Stable string key used for UI bindings and save keys.
    pub fn as_key(self) -> &'static str {
        match self {
            UpgradeId::Trampoline => "trampoline",
            UpgradeId::TapThrust => "tap_thrust",
            UpgradeId::PulseCharge => "pulse_charge",
            UpgradeId::ImpactValue => "impact_value",
            UpgradeId::AutoPulse => "auto_pulse",
            UpgradeId::BoosterRocket => "booster_rocket",
            UpgradeId::OrbitalDrones => "orbital_drones",
            UpgradeId::StageTwoBooster => "stage_two_booster",
            UpgradeId::KineticCapacitor => "kinetic_capacitor",
            UpgradeId::StageThreeWarp => "stage_three_warp",
        }
    }

    /// Looks up a run upgrade by its stable string key.
    pub fn from_key(key: &str) -> Option<UpgradeId> {
        match key {
            "trampoline" => Some(UpgradeId::Trampoline),
            "tap_thrust" => Some(UpgradeId::TapThrust),
            "pulse_charge" => Some(UpgradeId::PulseCharge),
            "impact_value" => Some(UpgradeId::ImpactValue),
            "auto_pulse" => Some(UpgradeId::AutoPulse),
            "booster_rocket" => Some(UpgradeId::BoosterRocket),
            "orbital_drones" => Some(UpgradeId::OrbitalDrones),
            "stage_two_booster" => Some(UpgradeId::StageTwoBooster),
            "kinetic_capacitor" => Some(UpgradeId::KineticCapacitor),
            "stage_three_warp" => Some(UpgradeId::StageThreeWarp),
            _ => None,
        }
    }

    /// Display name for UI panels.
    pub fn name(self) -> &'static str {
        match self {
            UpgradeId::Trampoline => "Vapor Trampoline",
            UpgradeId::TapThrust => "Pulse Thrust",
            UpgradeId::PulseCharge => "Charge Cells",
            UpgradeId::ImpactValue => "Impact Value",
            UpgradeId::AutoPulse => "Auto-Thruster",
            UpgradeId::BoosterRocket => "Booster Rocket",
            UpgradeId::OrbitalDrones => "Orbital Harvesters",
            UpgradeId::StageTwoBooster => "Stage-2 Ignition",
            UpgradeId::KineticCapacitor => "Kinetic Capacitor",
            UpgradeId::StageThreeWarp => "Stage-3 Warp Core",
        }
    }

    /// Level-aware description for UI tooltips/cards.
    pub fn description_for_level(self, level: u32) -> &'static str {
        match self {
            UpgradeId::Trampoline => {
                if level == 0 {
                    "Place an elastic neon trampoline underneath to repeat-bounce and retain height."
                } else {
                    "Retains more bounce height on every rebound and boosts landing Energy."
                }
            }
            UpgradeId::TapThrust => {
                "Stronger upward launch velocity on every click and auto-thruster pulse."
            }
            UpgradeId::PulseCharge => {
                "Increases max Charge per bounce so you can climb higher before dropping."
            }
            UpgradeId::ImpactValue => {
                "Multiplies Energy earned when crashing back down from peak altitude."
            }
            UpgradeId::AutoPulse => {
                if level == 0 {
                    "Automatically fires mid-air Charge boosts while climbing for AFK play."
                } else {
                    "Fires mid-air Charge pulses faster while climbing automatically."
                }
            }
            UpgradeId::BoosterRocket => {
                if level == 0 {
                    "Attach automatic plasma thrusters that burn upward off every launch."
                } else {
                    "Increases automatic rocket thrust and plasma burn duration."
                }
            }
            UpgradeId::OrbitalDrones => {
                if level == 0 {
                    "Deploy serene pastel collector satellites that harvest Energy passively in flight."
                } else {
                    "Boosts passive harvester output and scales higher with altitude."
                }
            }
            UpgradeId::StageTwoBooster => {
                if level == 0 {
                    "Ignites a high-altitude secondary burn automatically when passing 250m."
                } else {
                    "Increases Stage-2 high-altitude thrust and burn duration."
                }
            }
            UpgradeId::KineticCapacitor => {
                if level == 0 {
                    "Stores downward Meteor Re-Entry Slam momentum and discharges it as a trampoline slingshot boost."
                } else {
                    "Converts a higher share of Meteor Slam impact speed into upward slingshot velocity."
                }
            }
            UpgradeId::StageThreeWarp => {
                if level == 0 {
                    "Fires an automatic deep-space Stage-3 Warp burn when climbing past 10km."
                } else {
                    "Increases Stage-3 Warp thrust and duration for Megameter & Gigameter climbs."
                }
            }
        }
    }

    /// Short default description (level 0) for UI tooltips/cards.
    pub fn description(self) -> &'static str {
        self.description_for_level(0)
    }

    /// Optional level cap for this upgrade.
    pub fn max_level(self) -> Option<u32> {
        None
    }
}

/// Read-only UI snapshot of a single run upgrade (including bulk purchase preview).
#[derive(Debug, Clone, PartialEq)]
pub struct UpgradeView {
    pub id: UpgradeId,
    pub key: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub level: u32,
    pub max_level: Option<u32>,
    pub cost: f64,
    pub cost_formatted: String,
    pub bulk_count: u32,
    pub effect_label: String,
    pub can_afford: bool,
    pub is_maxed: bool,
    pub is_unlock: bool,
}

/// Owned run upgrade levels and derived balanced scaling helpers.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct UpgradeState {
    pub trampoline: u32,
    pub tap_thrust: u32,
    pub pulse_charge: u32,
    pub impact_value: u32,
    pub auto_pulse: u32,
    pub booster_rocket: u32,
    pub orbital_drones: u32,
    pub stage_two_booster: u32,
    pub kinetic_capacitor: u32,
    pub stage_three_warp: u32,
}

impl UpgradeState {
    pub fn level(self, id: UpgradeId) -> u32 {
        match id {
            UpgradeId::Trampoline => self.trampoline,
            UpgradeId::TapThrust => self.tap_thrust,
            UpgradeId::PulseCharge => self.pulse_charge,
            UpgradeId::ImpactValue => self.impact_value,
            UpgradeId::AutoPulse => self.auto_pulse,
            UpgradeId::BoosterRocket => self.booster_rocket,
            UpgradeId::OrbitalDrones => self.orbital_drones,
            UpgradeId::StageTwoBooster => self.stage_two_booster,
            UpgradeId::KineticCapacitor => self.kinetic_capacitor,
            UpgradeId::StageThreeWarp => self.stage_three_warp,
        }
    }

    pub fn add_levels(&mut self, id: UpgradeId, count: u32) {
        match id {
            UpgradeId::Trampoline => self.trampoline = self.trampoline.saturating_add(count),
            UpgradeId::TapThrust => self.tap_thrust = self.tap_thrust.saturating_add(count),
            UpgradeId::PulseCharge => self.pulse_charge = self.pulse_charge.saturating_add(count),
            UpgradeId::ImpactValue => self.impact_value = self.impact_value.saturating_add(count),
            UpgradeId::AutoPulse => self.auto_pulse = self.auto_pulse.saturating_add(count),
            UpgradeId::BoosterRocket => {
                self.booster_rocket = self.booster_rocket.saturating_add(count)
            }
            UpgradeId::OrbitalDrones => {
                self.orbital_drones = self.orbital_drones.saturating_add(count)
            }
            UpgradeId::StageTwoBooster => {
                self.stage_two_booster = self.stage_two_booster.saturating_add(count)
            }
            UpgradeId::KineticCapacitor => {
                self.kinetic_capacitor = self.kinetic_capacitor.saturating_add(count)
            }
            UpgradeId::StageThreeWarp => {
                self.stage_three_warp = self.stage_three_warp.saturating_add(count)
            }
        }
    }

    pub fn is_maxed(self, id: UpgradeId) -> bool {
        id.max_level().is_some_and(|max| self.level(id) >= max)
    }

    pub fn is_unlock(self, id: UpgradeId) -> bool {
        let level = self.level(id);
        match id {
            UpgradeId::Trampoline
            | UpgradeId::AutoPulse
            | UpgradeId::BoosterRocket
            | UpgradeId::OrbitalDrones
            | UpgradeId::StageTwoBooster
            | UpgradeId::KineticCapacitor
            | UpgradeId::StageThreeWarp => level == 0,
            UpgradeId::TapThrust | UpgradeId::PulseCharge | UpgradeId::ImpactValue => false,
        }
    }

    /// Cliff-structured idle cost curve: steep per-level scaling + ~10x jumps between major tiers
    /// so each tier plateaus naturally and rewards returning to the Store for the next breakthrough.
    pub fn cost_at_level(id: UpgradeId, level: u32) -> f64 {
        let exp = level.min(i32::MAX as u32) as i32;
        match id {
            UpgradeId::TapThrust => 25.0 * 2.15_f64.powi(exp),
            UpgradeId::ImpactValue => 35.0 * 2.10_f64.powi(exp),
            UpgradeId::PulseCharge => 50.0 * 2.45_f64.powi(exp),
            UpgradeId::Trampoline => 200.0 * 2.35_f64.powi(exp),
            UpgradeId::AutoPulse => 1_800.0 * 2.55_f64.powi(exp),
            UpgradeId::BoosterRocket => 18_000.0 * 2.95_f64.powi(exp),
            UpgradeId::OrbitalDrones => 150_000.0 * 2.65_f64.powi(exp),
            UpgradeId::StageTwoBooster => 1_800_000.0 * 3.15_f64.powi(exp),
            UpgradeId::KineticCapacitor => 25_000_000.0 * 3.25_f64.powi(exp),
            UpgradeId::StageThreeWarp => 500_000_000.0 * 3.50_f64.powi(exp),
        }
    }

    pub fn cost(self, id: UpgradeId) -> f64 {
        Self::cost_at_level(id, self.level(id))
    }

    /// Computes `(levels_to_buy, total_cost, can_afford)` for a given `BulkMode`.
    pub fn bulk_quote(self, id: UpgradeId, energy: f64, mode: BulkMode) -> (u32, f64, bool) {
        if self.is_maxed(id) {
            return (0, f64::INFINITY, false);
        }
        let start_lv = self.level(id);
        let max_cap = id
            .max_level()
            .map_or(MAX_BULK_PURCHASE, |m| m.saturating_sub(start_lv))
            .min(MAX_BULK_PURCHASE);
        if max_cap == 0 {
            return (0, f64::INFINITY, false);
        }

        let effective_mode = if self.is_unlock(id) {
            BulkMode::One
        } else {
            mode
        };

        match effective_mode {
            BulkMode::One => {
                let c = Self::cost_at_level(id, start_lv);
                let ok = energy.is_finite() && c.is_finite() && energy >= c;
                (1, c, ok)
            }
            BulkMode::Ten => {
                let target = 10_u32.min(max_cap);
                let mut total = 0.0_f64;
                for i in 0..target {
                    total += Self::cost_at_level(id, start_lv.saturating_add(i));
                    if !total.is_finite() {
                        return (target, f64::INFINITY, false);
                    }
                }
                let ok = energy.is_finite() && total.is_finite() && energy >= total;
                (target, total, ok)
            }
            BulkMode::Max => {
                let first = Self::cost_at_level(id, start_lv);
                if !energy.is_finite() || !first.is_finite() || energy < first {
                    return (1, first, false);
                }
                let mut total = 0.0_f64;
                let mut bought = 0_u32;
                for i in 0..max_cap {
                    let next_c = Self::cost_at_level(id, start_lv.saturating_add(i));
                    if !next_c.is_finite() || total + next_c > energy {
                        break;
                    }
                    total += next_c;
                    bought += 1;
                }
                (bought.max(1), total, bought >= 1)
            }
        }
    }

    pub fn can_afford(self, id: UpgradeId, energy: f64) -> bool {
        self.bulk_quote(id, energy, BulkMode::One).2
    }

    /// Fraction of peak bounce height retained on each elastic trampoline rebound (`0.55..=0.84`).
    /// Capped at `84%` so trampoline chains settle into clear altitude plateaus rather than runaway pumps.
    pub fn trampoline_retention_for_level(level: u32) -> f64 {
        if level == 0 {
            return 0.0;
        }
        let exp = (level - 1).min(i32::MAX as u32) as i32;
        (0.84 - 0.29 * 0.85_f64.powi(exp)).min(0.84)
    }

    pub fn trampoline_retention(self) -> f64 {
        Self::trampoline_retention_for_level(self.trampoline)
    }

    pub fn trampoline_multiplier_for_level(level: u32) -> f64 {
        1.0 + 0.20 * (level as f64)
    }

    pub fn trampoline_multiplier(self) -> f64 {
        Self::trampoline_multiplier_for_level(self.trampoline)
    }

    pub fn tap_launch_speed(self, warp_mult: f64) -> f64 {
        let exp = self.tap_thrust.min(i32::MAX as u32) as i32;
        16.32 * 1.14_f64.powi(exp) * warp_mult
    }

    pub fn max_charge(self, hyper_core_lv: u32, core: FlightCore) -> u32 {
        BASE_MAX_CHARGE
            .saturating_add(self.pulse_charge)
            .saturating_add(2_u32.saturating_mul(hyper_core_lv))
            .saturating_add(core.bonus_charge())
    }

    pub fn impact_base_value(self) -> f64 {
        let exp = self.impact_value.min(i32::MAX as u32) as i32;
        (1.0 + 0.65 * self.impact_value as f64) * 1.16_f64.powi(exp)
    }

    pub fn auto_pulse_interval_for_level(level: u32, hyper_core_lv: u32) -> f64 {
        if level == 0 {
            return 0.0;
        }
        let exp = (level - 1).min(i32::MAX as u32) as i32;
        let hc_exp = hyper_core_lv.min(i32::MAX as u32) as i32;
        (0.80 / (1.13_f64.powi(exp) * 1.18_f64.powi(hc_exp))).max(0.09)
    }

    pub fn auto_pulse_interval(self, hyper_core_lv: u32) -> f64 {
        Self::auto_pulse_interval_for_level(self.auto_pulse, hyper_core_lv)
    }

    pub fn rocket_burn_duration(self) -> f64 {
        if self.booster_rocket == 0 {
            return 0.0;
        }
        ((0.90 + 0.12 * (self.booster_rocket - 1) as f64).min(2.6)) * 0.735
    }

    pub fn rocket_accel(self, warp_mult: f64, core: FlightCore) -> f64 {
        if self.booster_rocket == 0 {
            return 0.0;
        }
        let exp = (self.booster_rocket - 1).min(i32::MAX as u32) as i32;
        99.9 * 1.28_f64.powi(exp) * warp_mult * core.rocket_thrust_mult()
    }

    pub fn stage_two_burn_duration(self) -> f64 {
        if self.stage_two_booster == 0 {
            return 0.0;
        }
        ((0.85 + 0.12 * (self.stage_two_booster - 1) as f64).min(2.4)) * 0.735
    }

    pub fn stage_two_accel(self, warp_mult: f64, core: FlightCore) -> f64 {
        if self.stage_two_booster == 0 {
            return 0.0;
        }
        let exp = (self.stage_two_booster - 1).min(i32::MAX as u32) as i32;
        286.75 * 1.34_f64.powi(exp) * warp_mult * core.rocket_thrust_mult()
    }

    /// Maximum fractional trampoline velocity boost from Kinetic Capacitor at full Meteor Slam (`0.10..=0.65`).
    pub fn kinetic_capacitor_boost(self) -> f64 {
        if self.kinetic_capacitor == 0 {
            return 0.0;
        }
        (0.10 + 0.05 * (self.kinetic_capacitor - 1) as f64).min(0.65)
    }

    pub fn stage_three_burn_duration(self) -> f64 {
        if self.stage_three_warp == 0 {
            return 0.0;
        }
        ((0.85 + 0.12 * (self.stage_three_warp - 1) as f64).min(2.2)) * 0.735
    }

    pub fn stage_three_accel(self, warp_mult: f64, core: FlightCore) -> f64 {
        if self.stage_three_warp == 0 {
            return 0.0;
        }
        let exp = (self.stage_three_warp - 1).min(i32::MAX as u32) as i32;
        1517.0 * 1.46_f64.powi(exp) * warp_mult * core.rocket_thrust_mult()
    }

    /// Passive base Energy/sec generated by Orbital Harvesters before zone/combo/prestige/milestone scaling.
    pub fn drone_base_eps(self, altitude: f64, core: FlightCore) -> f64 {
        if self.orbital_drones == 0 {
            return 0.0;
        }
        let exp = (self.orbital_drones - 1).min(i32::MAX as u32) as i32;
        let level_power = (self.orbital_drones as f64) * 1.28_f64.powi(exp);
        let alt_factor = 1.0 + (altitude.max(0.0) / 35.0).powf(0.70);
        level_power * alt_factor * self.impact_base_value() * 0.45 * core.drone_mult()
    }

    #[allow(clippy::too_many_arguments)]
    pub fn view(
        self,
        id: UpgradeId,
        energy: f64,
        prestige: PrestigeUpgradeState,
        core: FlightCore,
        mode: BulkMode,
        thrust_mult: f64,
        warp_stage_mult: f64,
    ) -> UpgradeView {
        let level = self.level(id);
        let max_level = id.max_level();
        let is_maxed = self.is_maxed(id);
        let is_unlock = self.is_unlock(id);
        let (bulk_count, cost, can_afford) = self.bulk_quote(id, energy, mode);
        let hyper_core_lv = prestige.hyper_core;

        let cost_formatted = if is_maxed {
            "MAX".to_string()
        } else {
            format_number(cost)
        };

        let effect_label = match id {
            UpgradeId::Trampoline => {
                if level == 0 {
                    "Unlock Repeat Bounce".to_string()
                } else {
                    let ret_pct = (self.trampoline_retention() * 100.0).round() as u32;
                    let mult = self.trampoline_multiplier();
                    format!("{ret_pct}% height kept • {mult:.2}x")
                }
            }
            UpgradeId::TapThrust => {
                let v = self.tap_launch_speed(thrust_mult);
                let single_boost_height = peak_altitude_for_launch_speed(v);
                format!("+{} / pulse", format_altitude(single_boost_height))
            }
            UpgradeId::PulseCharge => {
                format!("{} boosts / bounce", self.max_charge(hyper_core_lv, core))
            }
            UpgradeId::ImpactValue => {
                format!("{}x impact", format_number(self.impact_base_value()))
            }
            UpgradeId::AutoPulse => {
                if level == 0 {
                    "Unlock AFK Climb".to_string()
                } else {
                    let rate = 1.0 / self.auto_pulse_interval(hyper_core_lv);
                    format!("{rate:.1} pulses/sec")
                }
            }
            UpgradeId::BoosterRocket => {
                if level == 0 {
                    "Unlock Rocket Burn".to_string()
                } else {
                    let accel = self.rocket_accel(thrust_mult, core);
                    let dur = self.rocket_burn_duration();
                    format!("{} m/s² • {dur:.1}s", format_number(accel))
                }
            }
            UpgradeId::OrbitalDrones => {
                if level == 0 {
                    "Unlock Orbital Drones".to_string()
                } else {
                    let drone_count = level.min(6);
                    let base = self.drone_base_eps(0.0, core);
                    format!("{drone_count} drones • +{}/s base", format_number(base))
                }
            }
            UpgradeId::StageTwoBooster => {
                if level == 0 {
                    "Unlock 250m Stage-2".to_string()
                } else {
                    let accel = self.stage_two_accel(thrust_mult * warp_stage_mult, core);
                    let dur = self.stage_two_burn_duration();
                    format!("{} m/s² @250m • {dur:.1}s", format_number(accel))
                }
            }
            UpgradeId::KineticCapacitor => {
                if level == 0 {
                    "Unlock Slam Slingshot".to_string()
                } else {
                    let pct = (self.kinetic_capacitor_boost() * 100.0).round() as u32;
                    format!("Up to +{pct}% rebound speed")
                }
            }
            UpgradeId::StageThreeWarp => {
                if level == 0 {
                    "Unlock 10km Stage-3 Warp".to_string()
                } else {
                    let accel = self.stage_three_accel(thrust_mult * warp_stage_mult, core);
                    let dur = self.stage_three_burn_duration();
                    format!("{} m/s² @10km • {dur:.1}s", format_number(accel))
                }
            }
        };

        UpgradeView {
            id,
            key: id.as_key(),
            name: id.name(),
            description: id.description_for_level(level),
            level,
            max_level,
            cost,
            cost_formatted,
            bulk_count,
            effect_label,
            can_afford,
            is_maxed,
            is_unlock,
        }
    }
}

/// Identifiers for all permanent Horizon Shift prestige upgrades (purchased with Starlight Shards).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PrestigeUpgradeId {
    WarpThrust,
    StarlightYield,
    HyperCore,
    MeteorMastery,
    RingResonance,
    AutoBuyer,
}

impl PrestigeUpgradeId {
    /// Ordered list of all permanent prestige upgrades.
    pub const ALL: [PrestigeUpgradeId; 6] = [
        PrestigeUpgradeId::WarpThrust,
        PrestigeUpgradeId::StarlightYield,
        PrestigeUpgradeId::HyperCore,
        PrestigeUpgradeId::MeteorMastery,
        PrestigeUpgradeId::RingResonance,
        PrestigeUpgradeId::AutoBuyer,
    ];

    /// Stable string key used for UI bindings and save keys.
    pub fn as_key(self) -> &'static str {
        match self {
            PrestigeUpgradeId::WarpThrust => "warp_thrust",
            PrestigeUpgradeId::StarlightYield => "starlight_yield",
            PrestigeUpgradeId::HyperCore => "hyper_core",
            PrestigeUpgradeId::MeteorMastery => "meteor_mastery",
            PrestigeUpgradeId::RingResonance => "ring_resonance",
            PrestigeUpgradeId::AutoBuyer => "auto_buyer",
        }
    }

    /// Looks up a prestige upgrade by its stable string key.
    pub fn from_key(key: &str) -> Option<PrestigeUpgradeId> {
        match key {
            "warp_thrust" => Some(PrestigeUpgradeId::WarpThrust),
            "starlight_yield" => Some(PrestigeUpgradeId::StarlightYield),
            "hyper_core" => Some(PrestigeUpgradeId::HyperCore),
            "meteor_mastery" => Some(PrestigeUpgradeId::MeteorMastery),
            "ring_resonance" => Some(PrestigeUpgradeId::RingResonance),
            "auto_buyer" => Some(PrestigeUpgradeId::AutoBuyer),
            _ => None,
        }
    }

    /// Display name for UI panels.
    pub fn name(self) -> &'static str {
        match self {
            PrestigeUpgradeId::WarpThrust => "Warp Drive",
            PrestigeUpgradeId::StarlightYield => "Astral Harvest",
            PrestigeUpgradeId::HyperCore => "Hyper-Charge",
            PrestigeUpgradeId::MeteorMastery => "Meteor Core",
            PrestigeUpgradeId::RingResonance => "Prism Resonance",
            PrestigeUpgradeId::AutoBuyer => "Quantum Broker",
        }
    }

    /// Description for UI tooltips/cards.
    pub fn description(self) -> &'static str {
        match self {
            PrestigeUpgradeId::WarpThrust => {
                "Multiplies all upward thrust (Tap, Rockets, Stage-2, Stage-3) by 1.45x per level."
            }
            PrestigeUpgradeId::StarlightYield => {
                "Multiplies all Energy earned from pulses, rings, drones, and landings by 1.85x per level."
            }
            PrestigeUpgradeId::HyperCore => {
                "+2 permanent starting Charge Cells and 1.20x faster Auto-Thruster per level."
            }
            PrestigeUpgradeId::MeteorMastery => {
                "Boosts Meteor Re-Entry Slam multiplier (+1.0x/lv) and starts each Horizon Shift with Trampoline Lv 1."
            }
            PrestigeUpgradeId::RingResonance => {
                "Unlocks Golden Prism Rings (3x Energy & +2 Charge) and adds +15%/lv landing bonus per ring crossed on a climb."
            }
            PrestigeUpgradeId::AutoBuyer => {
                "Unlocks a toggleable Store Auto-Buyer that purchases the cheapest affordable run upgrade automatically."
            }
        }
    }

    pub fn max_level(self) -> Option<u32> {
        match self {
            PrestigeUpgradeId::AutoBuyer => Some(1),
            _ => None,
        }
    }
}

/// Read-only UI snapshot of a single permanent prestige upgrade.
#[derive(Debug, Clone, PartialEq)]
pub struct PrestigeUpgradeView {
    pub id: PrestigeUpgradeId,
    pub key: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub level: u32,
    pub max_level: Option<u32>,
    pub cost_shards: u64,
    pub cost_formatted: String,
    pub effect_label: String,
    pub can_afford: bool,
    pub is_maxed: bool,
}

/// Owned permanent prestige upgrade levels and scaling helpers.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct PrestigeUpgradeState {
    pub warp_thrust: u32,
    pub starlight_yield: u32,
    pub hyper_core: u32,
    pub meteor_mastery: u32,
    pub ring_resonance: u32,
    pub auto_buyer: u32,
}

impl PrestigeUpgradeState {
    pub fn level(self, id: PrestigeUpgradeId) -> u32 {
        match id {
            PrestigeUpgradeId::WarpThrust => self.warp_thrust,
            PrestigeUpgradeId::StarlightYield => self.starlight_yield,
            PrestigeUpgradeId::HyperCore => self.hyper_core,
            PrestigeUpgradeId::MeteorMastery => self.meteor_mastery,
            PrestigeUpgradeId::RingResonance => self.ring_resonance,
            PrestigeUpgradeId::AutoBuyer => self.auto_buyer,
        }
    }

    pub fn is_maxed(self, id: PrestigeUpgradeId) -> bool {
        id.max_level().is_some_and(|max| self.level(id) >= max)
    }

    pub fn increment(&mut self, id: PrestigeUpgradeId) {
        match id {
            PrestigeUpgradeId::WarpThrust => self.warp_thrust = self.warp_thrust.saturating_add(1),
            PrestigeUpgradeId::StarlightYield => {
                self.starlight_yield = self.starlight_yield.saturating_add(1)
            }
            PrestigeUpgradeId::HyperCore => self.hyper_core = self.hyper_core.saturating_add(1),
            PrestigeUpgradeId::MeteorMastery => {
                self.meteor_mastery = self.meteor_mastery.saturating_add(1)
            }
            PrestigeUpgradeId::RingResonance => {
                self.ring_resonance = self.ring_resonance.saturating_add(1)
            }
            PrestigeUpgradeId::AutoBuyer => self.auto_buyer = (self.auto_buyer + 1).min(1),
        }
    }

    pub fn cost_shards(self, id: PrestigeUpgradeId) -> u64 {
        let lv = self.level(id).min(i32::MAX as u32) as i32;
        let raw = match id {
            PrestigeUpgradeId::WarpThrust => 2.0 * 2.3_f64.powi(lv),
            PrestigeUpgradeId::StarlightYield => 2.0 * 2.2_f64.powi(lv),
            PrestigeUpgradeId::HyperCore => 3.0 * 2.4_f64.powi(lv),
            PrestigeUpgradeId::MeteorMastery => 4.0 * 2.5_f64.powi(lv),
            PrestigeUpgradeId::RingResonance => 3.0 * 2.3_f64.powi(lv),
            PrestigeUpgradeId::AutoBuyer => 6.0,
        };
        if raw.is_finite() {
            raw.round().clamp(1.0, u64::MAX as f64) as u64
        } else {
            u64::MAX
        }
    }

    pub fn can_afford(self, id: PrestigeUpgradeId, shards: u64) -> bool {
        !self.is_maxed(id) && shards >= self.cost_shards(id)
    }

    pub fn warp_thrust_mult(self) -> f64 {
        let lv = self.warp_thrust.min(i32::MAX as u32) as i32;
        1.45_f64.powi(lv)
    }

    pub fn starlight_yield_mult(self) -> f64 {
        let lv = self.starlight_yield.min(i32::MAX as u32) as i32;
        1.85_f64.powi(lv)
    }

    pub fn hyper_core_auto_speed(self) -> f64 {
        let lv = self.hyper_core.min(i32::MAX as u32) as i32;
        1.20_f64.powi(lv)
    }

    pub fn ring_resonance_per_ring(self) -> f64 {
        0.15 * (self.ring_resonance as f64)
    }

    pub fn view(self, id: PrestigeUpgradeId, shards: u64) -> PrestigeUpgradeView {
        let level = self.level(id);
        let max_level = id.max_level();
        let is_maxed = self.is_maxed(id);
        let cost_shards = self.cost_shards(id);
        let can_afford = self.can_afford(id, shards);
        let cost_formatted = if is_maxed {
            "OWNED".to_string()
        } else {
            format_number(cost_shards as f64)
        };

        let effect_label = match id {
            PrestigeUpgradeId::WarpThrust => {
                let mult = self.warp_thrust_mult();
                format!("{}x all thrust", format_multiplier(mult))
            }
            PrestigeUpgradeId::StarlightYield => {
                let mult = self.starlight_yield_mult();
                format!("{}x all energy", format_multiplier(mult))
            }
            PrestigeUpgradeId::HyperCore => {
                let spd = self.hyper_core_auto_speed();
                format!("+{} charge • {spd:.2}x auto", level.saturating_mul(2))
            }
            PrestigeUpgradeId::MeteorMastery => {
                let bonus = 1.0 * level as f64;
                if level == 0 {
                    format!("Slam +{bonus:.1}x")
                } else {
                    format!("Slam +{bonus:.1}x • Start Trampoline")
                }
            }
            PrestigeUpgradeId::RingResonance => {
                if level == 0 {
                    "Unlock Prism Rings".to_string()
                } else {
                    let pct = (self.ring_resonance_per_ring() * 100.0).round() as u32;
                    format!("Prism Rings • +{pct}% / ring")
                }
            }
            PrestigeUpgradeId::AutoBuyer => {
                if level == 0 {
                    "Unlock Store Auto-Buyer".to_string()
                } else {
                    "Auto-Buyer Unlocked".to_string()
                }
            }
        };

        PrestigeUpgradeView {
            id,
            key: id.as_key(),
            name: id.name(),
            description: id.description(),
            level,
            max_level,
            cost_shards,
            cost_formatted,
            effect_label,
            can_afford,
            is_maxed,
        }
    }
}

/// Permanent achievement milestones granting cumulative Energy bonuses across all runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MilestoneId {
    FirstFlight,
    CloudBreaker,
    HorizonSeeker,
    OrbitalVelocity,
    DeepSpace,
    PerfectRhythm,
    StreakMaster,
    RingRunner,
    MeteorBreaker,
    FirstShift,
}

impl MilestoneId {
    pub const ALL: [MilestoneId; 10] = [
        MilestoneId::FirstFlight,
        MilestoneId::CloudBreaker,
        MilestoneId::HorizonSeeker,
        MilestoneId::OrbitalVelocity,
        MilestoneId::DeepSpace,
        MilestoneId::PerfectRhythm,
        MilestoneId::StreakMaster,
        MilestoneId::RingRunner,
        MilestoneId::MeteorBreaker,
        MilestoneId::FirstShift,
    ];

    pub fn as_key(self) -> &'static str {
        match self {
            MilestoneId::FirstFlight => "first_flight",
            MilestoneId::CloudBreaker => "cloud_breaker",
            MilestoneId::HorizonSeeker => "horizon_seeker",
            MilestoneId::OrbitalVelocity => "orbital_velocity",
            MilestoneId::DeepSpace => "deep_space",
            MilestoneId::PerfectRhythm => "perfect_rhythm",
            MilestoneId::StreakMaster => "streak_master",
            MilestoneId::RingRunner => "ring_runner",
            MilestoneId::MeteorBreaker => "meteor_breaker",
            MilestoneId::FirstShift => "first_shift",
        }
    }

    pub fn from_key(key: &str) -> Option<MilestoneId> {
        match key {
            "first_flight" => Some(MilestoneId::FirstFlight),
            "cloud_breaker" => Some(MilestoneId::CloudBreaker),
            "horizon_seeker" => Some(MilestoneId::HorizonSeeker),
            "orbital_velocity" => Some(MilestoneId::OrbitalVelocity),
            "deep_space" => Some(MilestoneId::DeepSpace),
            "perfect_rhythm" => Some(MilestoneId::PerfectRhythm),
            "streak_master" => Some(MilestoneId::StreakMaster),
            "ring_runner" => Some(MilestoneId::RingRunner),
            "meteor_breaker" => Some(MilestoneId::MeteorBreaker),
            "first_shift" => Some(MilestoneId::FirstShift),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            MilestoneId::FirstFlight => "First Flight",
            MilestoneId::CloudBreaker => "Cloud Breaker",
            MilestoneId::HorizonSeeker => "Horizon Seeker",
            MilestoneId::OrbitalVelocity => "Orbital Velocity",
            MilestoneId::DeepSpace => "Deep Space",
            MilestoneId::PerfectRhythm => "Perfect Rhythm",
            MilestoneId::StreakMaster => "Momentum Flow",
            MilestoneId::RingRunner => "Ring Runner",
            MilestoneId::MeteorBreaker => "Meteor Impact",
            MilestoneId::FirstShift => "Horizon Shifter",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            MilestoneId::FirstFlight => "Reach 25m altitude.",
            MilestoneId::CloudBreaker => "Reach 100m altitude.",
            MilestoneId::HorizonSeeker => "Reach 2.5km altitude.",
            MilestoneId::OrbitalVelocity => "Reach 10km altitude.",
            MilestoneId::DeepSpace => "Reach 1Mm altitude.",
            MilestoneId::PerfectRhythm => "Land 5 Perfect Trampoline Bounces.",
            MilestoneId::StreakMaster => "Build a 10-bounce trampoline streak.",
            MilestoneId::RingRunner => "Fly through 25 floating Sky Rings.",
            MilestoneId::MeteorBreaker => "Land a 2.0x+ Meteor Re-Entry Slam.",
            MilestoneId::FirstShift => "Complete your first Horizon Shift prestige.",
        }
    }

    /// Permanent additive Energy bonus granted when unlocked (e.g. `0.15` = `+15%`).
    pub fn energy_bonus(self) -> f64 {
        match self {
            MilestoneId::FirstFlight => 0.10,
            MilestoneId::CloudBreaker => 0.15,
            MilestoneId::HorizonSeeker => 0.20,
            MilestoneId::OrbitalVelocity => 0.30,
            MilestoneId::DeepSpace => 0.50,
            MilestoneId::PerfectRhythm => 0.15,
            MilestoneId::StreakMaster => 0.20,
            MilestoneId::RingRunner => 0.15,
            MilestoneId::MeteorBreaker => 0.15,
            MilestoneId::FirstShift => 0.25,
        }
    }
}

/// Emitted when a permanent achievement milestone unlocks for the first time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MilestoneUnlockEvent {
    pub id: MilestoneId,
    pub name: &'static str,
    pub bonus_pct: u32,
}

/// Read-only UI snapshot of a single achievement milestone.
#[derive(Debug, Clone, PartialEq)]
pub struct MilestoneView {
    pub id: MilestoneId,
    pub key: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub bonus_label: String,
    pub progress_label: String,
    pub progress_frac: f64,
    pub unlocked: bool,
}

/// Result of claiming offline idle earnings when returning to a saved session.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct OfflineReport {
    pub elapsed_secs: u64,
    pub energy_gained: f64,
}

fn format_multiplier(mult: f64) -> String {
    if mult >= 1_000.0 {
        return format_number(mult);
    }
    if (mult - mult.round()).abs() < 1e-6 {
        return format!("{:.0}", mult.round());
    }
    if ((mult * 10.0) - (mult * 10.0).round()).abs() < 1e-6 {
        return format!("{mult:.1}");
    }
    if mult < 10.0 {
        format!("{mult:.2}")
    } else {
        format!("{mult:.1}")
    }
}

/// Tracks energy earned over a rolling 20-second window.
#[derive(Debug, Clone, Default)]
pub(crate) struct RollingEps {
    elapsed_time: f64,
    samples: VecDeque<(f64, f64)>,
}

impl RollingEps {
    pub fn advance(&mut self, dt: f32) {
        if dt.is_finite() && dt > 0.0 {
            self.elapsed_time += dt as f64;
            self.prune();
        }
    }

    pub fn record(&mut self, amount: f64) {
        if amount.is_finite() && amount > 0.0 {
            self.prune();
            self.samples.push_back((self.elapsed_time, amount));
        }
    }

    pub fn rate(&self) -> f64 {
        if self.elapsed_time <= 0.0 {
            return 0.0;
        }
        let cutoff = self.elapsed_time - EPS_WINDOW_SECS;
        let sum: f64 = self
            .samples
            .iter()
            .filter(|&&(t, _)| t >= cutoff)
            .map(|&(_, delta)| delta)
            .sum();
        sum / self.elapsed_time.clamp(1.0, EPS_WINDOW_SECS)
    }

    fn prune(&mut self) {
        let cutoff = self.elapsed_time - EPS_WINDOW_SECS;
        while self.samples.front().is_some_and(|&(t, _)| t < cutoff) {
            self.samples.pop_front();
        }
    }
}
