//! Act II & III Endgame systems: Cosmic Fold (2nd Prestige / Void Prisms), Echo Orb & Void Relics,
//! 6 Cosmic Challenges, and the 5-stage Astral Beacon finale monument.

use serde::{Deserialize, Serialize};

use crate::format::{format_altitude, format_number};

/// Minimum lifetime/run altitude (1Mm = 1,000,000m) required to perform a Cosmic Fold.
pub const COSMIC_FOLD_MIN_ALTITUDE: f64 = 1_000_000.0;
/// Total stages required to complete the Astral Beacon endgame monument.
pub const ASTRAL_BEACON_MAX_STAGE: u32 = 5;
/// Altitude required to finish the final Stage 5 of the Astral Beacon (`10Gm Infinite Vapor`).
pub const ASTRAL_BEACON_FINAL_ALTITUDE: f64 = 10_000_000_000.0;

/// Permanent Void Prism Relics unlocked via Cosmic Fold (2nd prestige layer).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VoidRelicId {
    EchoOrb,
    ChronoLab,
    InfiniteStreak,
    AstralHeadstart,
}

impl VoidRelicId {
    pub const ALL: [VoidRelicId; 4] = [
        VoidRelicId::EchoOrb,
        VoidRelicId::ChronoLab,
        VoidRelicId::InfiniteStreak,
        VoidRelicId::AstralHeadstart,
    ];

    pub fn as_key(self) -> &'static str {
        match self {
            VoidRelicId::EchoOrb => "echo_orb",
            VoidRelicId::ChronoLab => "chrono_lab",
            VoidRelicId::InfiniteStreak => "infinite_streak",
            VoidRelicId::AstralHeadstart => "astral_headstart",
        }
    }

    pub fn from_key(key: &str) -> Option<VoidRelicId> {
        match key {
            "echo_orb" => Some(VoidRelicId::EchoOrb),
            "chrono_lab" => Some(VoidRelicId::ChronoLab),
            "infinite_streak" => Some(VoidRelicId::InfiniteStreak),
            "astral_headstart" => Some(VoidRelicId::AstralHeadstart),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            VoidRelicId::EchoOrb => "Echo Orb",
            VoidRelicId::ChronoLab => "Chrono Lab",
            VoidRelicId::InfiniteStreak => "Infinite Streak",
            VoidRelicId::AstralHeadstart => "Astral Headstart",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            VoidRelicId::EchoOrb => {
                "Manifests a serene pastel Echo Orb bouncing alongside you (+50% all Energy per level)."
            }
            VoidRelicId::ChronoLab => {
                "Halves real-time Research Lab durations per level (down to 10%)."
            }
            VoidRelicId::InfiniteStreak => {
                "Raises Bounce Streak cap by +30 bounces (+3.0x max combo) per level."
            }
            VoidRelicId::AstralHeadstart => {
                "Start every Horizon Shift & Cosmic Fold with Trampoline, Auto-Thruster, and Booster Rocket Lv 1."
            }
        }
    }

    pub fn max_level(self) -> Option<u32> {
        match self {
            VoidRelicId::AstralHeadstart => Some(1),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct VoidRelicState {
    pub echo_orb: u32,
    pub chrono_lab: u32,
    pub infinite_streak: u32,
    pub astral_headstart: u32,
}

impl VoidRelicState {
    pub fn level(self, id: VoidRelicId) -> u32 {
        match id {
            VoidRelicId::EchoOrb => self.echo_orb,
            VoidRelicId::ChronoLab => self.chrono_lab,
            VoidRelicId::InfiniteStreak => self.infinite_streak,
            VoidRelicId::AstralHeadstart => self.astral_headstart,
        }
    }

    pub fn is_maxed(self, id: VoidRelicId) -> bool {
        id.max_level().is_some_and(|m| self.level(id) >= m)
    }

    pub fn increment(&mut self, id: VoidRelicId) {
        match id {
            VoidRelicId::EchoOrb => self.echo_orb = self.echo_orb.saturating_add(1),
            VoidRelicId::ChronoLab => self.chrono_lab = self.chrono_lab.saturating_add(1),
            VoidRelicId::InfiniteStreak => {
                self.infinite_streak = self.infinite_streak.saturating_add(1)
            }
            VoidRelicId::AstralHeadstart => {
                self.astral_headstart = (self.astral_headstart + 1).min(1)
            }
        }
    }

    pub fn cost_prisms(self, id: VoidRelicId) -> u64 {
        let lv = self.level(id).min(24) as i32;
        let raw = match id {
            VoidRelicId::EchoOrb => 1.0 * 2.0_f64.powi(lv),
            VoidRelicId::ChronoLab => 1.0 * 2.0_f64.powi(lv),
            VoidRelicId::InfiniteStreak => 2.0 * 2.5_f64.powi(lv),
            VoidRelicId::AstralHeadstart => 3.0,
        };
        raw.round().clamp(1.0, u64::MAX as f64) as u64
    }

    pub fn can_afford(self, id: VoidRelicId, prisms: u64) -> bool {
        !self.is_maxed(id) && prisms >= self.cost_prisms(id)
    }

    pub fn echo_orb_energy_mult(self) -> f64 {
        1.0 + 0.50 * (self.echo_orb as f64)
    }

    pub fn lab_duration_scale(self) -> f64 {
        let lv = self.chrono_lab.min(10) as i32;
        0.5_f64.powi(lv).max(0.10)
    }

    pub fn extra_streak_cap(self) -> u32 {
        self.infinite_streak.saturating_mul(30)
    }

    pub fn view(self, id: VoidRelicId, prisms: u64) -> VoidRelicView {
        let level = self.level(id);
        let is_maxed = self.is_maxed(id);
        let cost = self.cost_prisms(id);
        let can_afford = self.can_afford(id, prisms);
        let effect_label = match id {
            VoidRelicId::EchoOrb => format!("{:.1}x Echo Energy", self.echo_orb_energy_mult()),
            VoidRelicId::ChronoLab => {
                format!(
                    "{}% lab duration",
                    (self.lab_duration_scale() * 100.0).round() as u32
                )
            }
            VoidRelicId::InfiniteStreak => {
                format!("+{} max streak", self.extra_streak_cap())
            }
            VoidRelicId::AstralHeadstart => {
                if level == 0 {
                    "Keep Early Tiers".to_string()
                } else {
                    "Active on Reset".to_string()
                }
            }
        };
        VoidRelicView {
            id,
            key: id.as_key(),
            name: id.name(),
            description: id.description(),
            level,
            max_level: id.max_level(),
            cost_prisms: cost,
            cost_formatted: if is_maxed {
                "OWNED".to_string()
            } else {
                format!("{} ◈", format_number(cost as f64))
            },
            effect_label,
            can_afford,
            is_maxed,
        }
    }
}

/// UI snapshot of a Void Prism Relic.
#[derive(Debug, Clone, PartialEq)]
pub struct VoidRelicView {
    pub id: VoidRelicId,
    pub key: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub level: u32,
    pub max_level: Option<u32>,
    pub cost_prisms: u64,
    pub cost_formatted: String,
    pub effect_label: String,
    pub can_afford: bool,
    pub is_maxed: bool,
}

/// 6 Optional Cosmic Challenges with rule twists and permanent Energy rewards.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ChallengeId {
    AfkAscent,
    HeavyGravity,
    PureElastic,
    SingleCharge,
    FreefallSprint,
    OrbitalTrial,
}

impl ChallengeId {
    pub const ALL: [ChallengeId; 6] = [
        ChallengeId::AfkAscent,
        ChallengeId::HeavyGravity,
        ChallengeId::PureElastic,
        ChallengeId::SingleCharge,
        ChallengeId::FreefallSprint,
        ChallengeId::OrbitalTrial,
    ];

    pub fn as_key(self) -> &'static str {
        match self {
            ChallengeId::AfkAscent => "afk_ascent",
            ChallengeId::HeavyGravity => "heavy_gravity",
            ChallengeId::PureElastic => "pure_elastic",
            ChallengeId::SingleCharge => "single_charge",
            ChallengeId::FreefallSprint => "freefall_sprint",
            ChallengeId::OrbitalTrial => "orbital_trial",
        }
    }

    pub fn from_key(key: &str) -> Option<ChallengeId> {
        match key {
            "afk_ascent" => Some(ChallengeId::AfkAscent),
            "heavy_gravity" => Some(ChallengeId::HeavyGravity),
            "pure_elastic" => Some(ChallengeId::PureElastic),
            "single_charge" => Some(ChallengeId::SingleCharge),
            "freefall_sprint" => Some(ChallengeId::FreefallSprint),
            "orbital_trial" => Some(ChallengeId::OrbitalTrial),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            ChallengeId::AfkAscent => "AFK Ascent",
            ChallengeId::HeavyGravity => "Heavy Gravity",
            ChallengeId::PureElastic => "Pure Elastic",
            ChallengeId::SingleCharge => "Precision Pulse",
            ChallengeId::FreefallSprint => "Freefall Sprint",
            ChallengeId::OrbitalTrial => "Deep Orbit Trial",
        }
    }

    pub fn rule_description(self) -> &'static str {
        match self {
            ChallengeId::AfkAscent => "Manual taps disabled. Reach 500m with automation & drones.",
            ChallengeId::HeavyGravity => "2.0x gravitational pull. Reach 1.5km altitude.",
            ChallengeId::PureElastic => "All Booster & Warp Rockets disabled. Reach 1.0km.",
            ChallengeId::SingleCharge => "Max Charge locked to 1. Master Rings & Perfects to 800m.",
            ChallengeId::FreefallSprint => "Trampoline disabled. Single-climb burst to 600m.",
            ChallengeId::OrbitalTrial => "1.6x gravity & 1.5x upgrade costs. Reach 100km.",
        }
    }

    pub fn target_altitude(self) -> f64 {
        match self {
            ChallengeId::AfkAscent => 500.0,
            ChallengeId::HeavyGravity => 1_500.0,
            ChallengeId::PureElastic => 1_000.0,
            ChallengeId::SingleCharge => 800.0,
            ChallengeId::FreefallSprint => 600.0,
            ChallengeId::OrbitalTrial => 100_000.0,
        }
    }

    pub fn energy_bonus(self) -> f64 {
        match self {
            ChallengeId::OrbitalTrial => 0.50,
            _ => 0.35,
        }
    }

    pub fn gravity_multiplier(self) -> f64 {
        match self {
            ChallengeId::HeavyGravity => 2.0,
            ChallengeId::OrbitalTrial => 1.6,
            _ => 1.0,
        }
    }

    pub fn cost_multiplier(self) -> f64 {
        match self {
            ChallengeId::OrbitalTrial => 1.5,
            _ => 1.0,
        }
    }
}

/// Emitted when an active Cosmic Challenge reaches its target altitude.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChallengeCompleteEvent {
    pub id: ChallengeId,
    pub name: &'static str,
    pub bonus_pct: u32,
}

/// UI snapshot of a single Cosmic Challenge.
#[derive(Debug, Clone, PartialEq)]
pub struct ChallengeView {
    pub id: ChallengeId,
    pub key: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub target_formatted: String,
    pub reward_label: String,
    pub completed: bool,
    pub active: bool,
}

impl ChallengeView {
    pub fn build(id: ChallengeId, completed: bool, active: bool) -> Self {
        Self {
            id,
            key: id.as_key(),
            name: id.name(),
            description: id.rule_description(),
            target_formatted: format_altitude(id.target_altitude()),
            reward_label: format!("+{}% Energy", (id.energy_bonus() * 100.0).round() as u32),
            completed,
            active,
        }
    }
}

/// Cost in Energy for each stage (0..5) of the endgame Astral Beacon monument.
pub fn astral_beacon_stage_cost(stage: u32) -> f64 {
    match stage {
        0 => 1.0e12,
        1 => 1.0e15,
        2 => 1.0e18,
        3 => 1.0e21,
        4 => 1.0e24,
        _ => f64::INFINITY,
    }
}

pub fn astral_beacon_stage_name(stage: u32) -> &'static str {
    match stage {
        0 => "Stage I: Prism Foundation",
        1 => "Stage II: Harmonic Spire",
        2 => "Stage III: Orbital Ring Array",
        3 => "Stage IV: Vapor Dyson Core",
        4 => "Stage V: Infinite Vapor Ignition",
        _ => "ASTRAL BEACON COMPLETE",
    }
}
