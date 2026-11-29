//! Layer-1 upgrade definitions, scaling formulas, and rolling EPS tracking.

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};

use crate::format::format_number;

/// Maximum number of `SpawnBall` purchases (1 initial + 23 spawned = 24 orbs).
pub const MAX_SPAWN_BALL_LEVEL: u32 = 23;
/// Maximum visual trampoline launch speed (chamber units/sec) before excess becomes multiplier.
pub const MAX_TRAMPOLINE_LAUNCH_SPEED: f32 = 2.65;
/// Maximum tap upward launch speed (chamber units/sec).
pub const MAX_TAP_LAUNCH_SPEED: f32 = 2.15;

const EPS_WINDOW_SECS: f64 = 5.0;

/// Identifiers for all Layer-1 upgrades.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum UpgradeId {
    Trampoline,
    BounceValue,
    Enclosure,
    SpawnBall,
    TapPower,
}

impl UpgradeId {
    /// Ordered list of all Layer-1 upgrades.
    pub const ALL: [UpgradeId; 5] = [
        UpgradeId::Trampoline,
        UpgradeId::BounceValue,
        UpgradeId::Enclosure,
        UpgradeId::SpawnBall,
        UpgradeId::TapPower,
    ];

    /// Stable string key used for UI bindings and save keys.
    pub fn as_key(self) -> &'static str {
        match self {
            UpgradeId::Trampoline => "trampoline",
            UpgradeId::BounceValue => "bounce_value",
            UpgradeId::Enclosure => "enclosure",
            UpgradeId::SpawnBall => "spawn_ball",
            UpgradeId::TapPower => "tap_power",
        }
    }

    /// Looks up an upgrade by its stable string key.
    pub fn from_key(key: &str) -> Option<UpgradeId> {
        match key {
            "trampoline" => Some(UpgradeId::Trampoline),
            "bounce_value" => Some(UpgradeId::BounceValue),
            "enclosure" => Some(UpgradeId::Enclosure),
            "spawn_ball" => Some(UpgradeId::SpawnBall),
            "tap_power" => Some(UpgradeId::TapPower),
            _ => None,
        }
    }

    /// Display name for UI panels.
    pub fn name(self) -> &'static str {
        match self {
            UpgradeId::Trampoline => "Trampoline",
            UpgradeId::BounceValue => "Pulse Value",
            UpgradeId::Enclosure => "Force Box",
            UpgradeId::SpawnBall => "Spawn Orb",
            UpgradeId::TapPower => "Tap Impulse",
        }
    }

    /// Level-aware description for UI tooltips/cards.
    pub fn description_for_level(self, level: u32) -> &'static str {
        match self {
            UpgradeId::Trampoline => {
                if level == 0 {
                    "Place an elastic trampoline underneath for perpetual auto-bouncing."
                } else {
                    "Stronger trampoline launch impulse and rebound energy."
                }
            }
            UpgradeId::BounceValue => "Increases base energy earned from every bounce and tap.",
            UpgradeId::Enclosure => match level {
                0 => "Adds a luminous ceiling above the trampoline for rapid rebounds.",
                1 => "Seals left & right force walls for full 4-wall box ricochets.",
                _ => "Tightens and supercharges the box for faster high-value impacts.",
            },
            UpgradeId::SpawnBall => "Adds another cosmic orb bouncing across the chamber.",
            UpgradeId::TapPower => "Stronger upward tap launch and bonus active tap energy.",
        }
    }

    /// Short default description (level 0) for UI tooltips/cards.
    pub fn description(self) -> &'static str {
        self.description_for_level(0)
    }

    /// Optional level cap for this upgrade.
    pub fn max_level(self) -> Option<u32> {
        match self {
            UpgradeId::SpawnBall => Some(MAX_SPAWN_BALL_LEVEL),
            UpgradeId::Trampoline
            | UpgradeId::BounceValue
            | UpgradeId::Enclosure
            | UpgradeId::TapPower => None,
        }
    }
}

/// Read-only UI snapshot of a single upgrade.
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
    pub effect_label: String,
    pub can_afford: bool,
    pub is_maxed: bool,
    pub is_unlock: bool,
}

/// Owned upgrade levels and derived scaling helpers.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct UpgradeState {
    pub trampoline: u32,
    pub bounce_value: u32,
    pub enclosure: u32,
    pub spawn_ball: u32,
    pub tap_power: u32,
}

impl UpgradeState {
    pub fn level(self, id: UpgradeId) -> u32 {
        match id {
            UpgradeId::Trampoline => self.trampoline,
            UpgradeId::BounceValue => self.bounce_value,
            UpgradeId::Enclosure => self.enclosure,
            UpgradeId::SpawnBall => self.spawn_ball,
            UpgradeId::TapPower => self.tap_power,
        }
    }

    pub fn increment(&mut self, id: UpgradeId) {
        match id {
            UpgradeId::Trampoline => self.trampoline = self.trampoline.saturating_add(1),
            UpgradeId::BounceValue => self.bounce_value = self.bounce_value.saturating_add(1),
            UpgradeId::Enclosure => self.enclosure = self.enclosure.saturating_add(1),
            UpgradeId::SpawnBall => {
                self.spawn_ball = self.spawn_ball.saturating_add(1).min(MAX_SPAWN_BALL_LEVEL);
            }
            UpgradeId::TapPower => self.tap_power = self.tap_power.saturating_add(1),
        }
    }

    pub fn is_maxed(self, id: UpgradeId) -> bool {
        id.max_level().is_some_and(|max| self.level(id) >= max)
    }

    pub fn is_unlock(self, id: UpgradeId) -> bool {
        let level = self.level(id);
        match id {
            UpgradeId::Trampoline => level == 0,
            UpgradeId::Enclosure => level <= 1,
            UpgradeId::BounceValue | UpgradeId::SpawnBall | UpgradeId::TapPower => false,
        }
    }

    pub fn cost(self, id: UpgradeId) -> f64 {
        let level = self.level(id);
        let exp = level.min(i32::MAX as u32) as i32;
        match id {
            UpgradeId::Trampoline => 10.0 * 1.75_f64.powi(exp),
            UpgradeId::BounceValue => 15.0 * 1.55_f64.powi(exp),
            UpgradeId::Enclosure => match level {
                0 => 60.0,
                1 => 160.0,
                _ => 160.0 * 2.15_f64.powi((level - 1).min(i32::MAX as u32) as i32),
            },
            UpgradeId::SpawnBall => 35.0 * 2.10_f64.powi(exp),
            UpgradeId::TapPower => 20.0 * 1.65_f64.powi(exp),
        }
    }

    pub fn can_afford(self, id: UpgradeId, energy: f64) -> bool {
        if self.is_maxed(id) {
            return false;
        }
        let cost = self.cost(id);
        energy.is_finite() && cost.is_finite() && energy >= cost
    }

    pub fn base_bounce_value(self) -> f64 {
        let level = self.bounce_value;
        let exp = level.min(i32::MAX as u32) as i32;
        (1.0 + level as f64) * 1.25_f64.powi(exp)
    }

    pub fn trampoline_raw_speed(self) -> f64 {
        if self.trampoline == 0 {
            return 0.0;
        }
        1.38 + 0.14 * (self.trampoline - 1) as f64
    }

    pub fn trampoline_launch_speed(self) -> f32 {
        if self.trampoline == 0 {
            return 0.0;
        }
        (self.trampoline_raw_speed() as f32).min(MAX_TRAMPOLINE_LAUNCH_SPEED)
    }

    pub fn trampoline_multiplier(self) -> f64 {
        if self.trampoline == 0 {
            return 1.0;
        }
        let raw = self.trampoline_raw_speed();
        let base_mult = 1.0 + 0.25 * (self.trampoline - 1) as f64;
        let overdrive = (raw / f64::from(MAX_TRAMPOLINE_LAUNCH_SPEED)).max(1.0);
        base_mult * overdrive
    }

    pub fn ceiling_y(self) -> Option<f32> {
        if self.enclosure == 0 {
            None
        } else {
            Some((0.34 + 0.015 * (self.enclosure.saturating_sub(2) as f32)).min(0.44))
        }
    }

    pub fn has_side_walls(self) -> bool {
        self.enclosure >= 2
    }

    pub fn enclosure_multiplier(self) -> f64 {
        match self.enclosure {
            0 => 1.0,
            1 => 1.35,
            level => {
                let exp = (level - 2).min(i32::MAX as u32) as i32;
                1.65 * 1.30_f64.powi(exp)
            }
        }
    }

    pub fn tap_energy(self) -> f64 {
        self.base_bounce_value() * (1.0 + 0.85 * self.tap_power as f64)
    }

    pub fn tap_launch_speed(self) -> f32 {
        (1.24 + 0.08 * self.tap_power as f32).min(MAX_TAP_LAUNCH_SPEED)
    }

    pub fn view(self, id: UpgradeId, energy: f64) -> UpgradeView {
        let level = self.level(id);
        let max_level = id.max_level();
        let is_maxed = self.is_maxed(id);
        let cost = self.cost(id);
        let can_afford = self.can_afford(id, energy);
        let is_unlock = self.is_unlock(id);
        let cost_formatted = if is_maxed {
            "MAX".to_string()
        } else {
            format_number(cost)
        };

        let effect_label = match id {
            UpgradeId::Trampoline => {
                if level == 0 {
                    "Unlock Auto-Bounce".to_string()
                } else {
                    format!("Auto • {:.2}x", self.trampoline_multiplier())
                }
            }
            UpgradeId::BounceValue => {
                format!("{} / bounce", format_number(self.base_bounce_value()))
            }
            UpgradeId::Enclosure => match level {
                0 => "Unlock Ceiling".to_string(),
                1 => "Unlock Full Box".to_string(),
                _ => format!("Box • {:.2}x", self.enclosure_multiplier()),
            },
            UpgradeId::SpawnBall => {
                format!(
                    "{} / {} orbs",
                    1 + self.spawn_ball,
                    1 + MAX_SPAWN_BALL_LEVEL
                )
            }
            UpgradeId::TapPower => {
                format!("+{} / tap", format_number(self.tap_energy()))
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
            effect_label,
            can_afford,
            is_maxed,
            is_unlock,
        }
    }
}

/// Tracks energy earned over a rolling 5-second window.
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
