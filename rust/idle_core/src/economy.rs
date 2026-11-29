//! Sky-climb upgrade definitions, scaling formulas, and rolling EPS tracking.

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};

use crate::format::{format_altitude, format_number};
use crate::physics::GRAVITY;

/// Initial per-bounce Charge capacity before `PulseCharge` upgrades.
pub const BASE_MAX_CHARGE: u32 = 4;

const EPS_WINDOW_SECS: f64 = 5.0;

/// Identifiers for all SkyClimb upgrades.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum UpgradeId {
    Trampoline,
    TapThrust,
    PulseCharge,
    ImpactValue,
    AutoPulse,
}

impl UpgradeId {
    /// Ordered list of all SkyClimb upgrades.
    pub const ALL: [UpgradeId; 5] = [
        UpgradeId::Trampoline,
        UpgradeId::TapThrust,
        UpgradeId::PulseCharge,
        UpgradeId::ImpactValue,
        UpgradeId::AutoPulse,
    ];

    /// Stable string key used for UI bindings and save keys.
    pub fn as_key(self) -> &'static str {
        match self {
            UpgradeId::Trampoline => "trampoline",
            UpgradeId::TapThrust => "tap_thrust",
            UpgradeId::PulseCharge => "pulse_charge",
            UpgradeId::ImpactValue => "impact_value",
            UpgradeId::AutoPulse => "auto_pulse",
        }
    }

    /// Looks up an upgrade by its stable string key.
    pub fn from_key(key: &str) -> Option<UpgradeId> {
        match key {
            "trampoline" => Some(UpgradeId::Trampoline),
            "tap_thrust" => Some(UpgradeId::TapThrust),
            "pulse_charge" => Some(UpgradeId::PulseCharge),
            "impact_value" => Some(UpgradeId::ImpactValue),
            "auto_pulse" => Some(UpgradeId::AutoPulse),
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
        }
    }

    /// Level-aware description for UI tooltips/cards.
    pub fn description_for_level(self, level: u32) -> &'static str {
        match self {
            UpgradeId::Trampoline => {
                if level == 0 {
                    "Place an elastic neon trampoline underneath for perpetual idle bouncing."
                } else {
                    "Higher idle bounce baseline, momentum retention, and impact bonus."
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
                    "Automatically fires mid-air Charge boosts while airborne for AFK climbing."
                } else {
                    "Fires mid-air Charge pulses faster while climbing automatically."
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
    pub tap_thrust: u32,
    pub pulse_charge: u32,
    pub impact_value: u32,
    pub auto_pulse: u32,
}

impl UpgradeState {
    pub fn level(self, id: UpgradeId) -> u32 {
        match id {
            UpgradeId::Trampoline => self.trampoline,
            UpgradeId::TapThrust => self.tap_thrust,
            UpgradeId::PulseCharge => self.pulse_charge,
            UpgradeId::ImpactValue => self.impact_value,
            UpgradeId::AutoPulse => self.auto_pulse,
        }
    }

    pub fn increment(&mut self, id: UpgradeId) {
        match id {
            UpgradeId::Trampoline => self.trampoline = self.trampoline.saturating_add(1),
            UpgradeId::TapThrust => self.tap_thrust = self.tap_thrust.saturating_add(1),
            UpgradeId::PulseCharge => self.pulse_charge = self.pulse_charge.saturating_add(1),
            UpgradeId::ImpactValue => self.impact_value = self.impact_value.saturating_add(1),
            UpgradeId::AutoPulse => self.auto_pulse = self.auto_pulse.saturating_add(1),
        }
    }

    pub fn is_maxed(self, id: UpgradeId) -> bool {
        id.max_level().is_some_and(|max| self.level(id) >= max)
    }

    pub fn is_unlock(self, id: UpgradeId) -> bool {
        let level = self.level(id);
        match id {
            UpgradeId::Trampoline | UpgradeId::AutoPulse => level == 0,
            UpgradeId::TapThrust | UpgradeId::PulseCharge | UpgradeId::ImpactValue => false,
        }
    }

    pub fn cost(self, id: UpgradeId) -> f64 {
        let level = self.level(id);
        let exp = level.min(i32::MAX as u32) as i32;
        match id {
            UpgradeId::Trampoline => 20.0 * 1.80_f64.powi(exp),
            UpgradeId::TapThrust => 12.0 * 1.60_f64.powi(exp),
            UpgradeId::PulseCharge => 15.0 * 1.68_f64.powi(exp),
            UpgradeId::ImpactValue => 18.0 * 1.58_f64.powi(exp),
            UpgradeId::AutoPulse => 55.0 * 1.95_f64.powi(exp),
        }
    }

    pub fn can_afford(self, id: UpgradeId, energy: f64) -> bool {
        if self.is_maxed(id) {
            return false;
        }
        let cost = self.cost(id);
        energy.is_finite() && cost.is_finite() && energy >= cost
    }

    pub fn trampoline_base_launch_speed(self) -> f64 {
        if self.trampoline == 0 {
            return 0.0;
        }
        let exp = (self.trampoline - 1).min(i32::MAX as u32) as i32;
        16.0 * 1.18_f64.powi(exp)
    }

    pub fn trampoline_retention(self) -> f64 {
        if self.trampoline == 0 {
            return 0.0;
        }
        (0.68 + 0.03 * (self.trampoline - 1) as f64).min(0.94)
    }

    pub fn trampoline_multiplier(self) -> f64 {
        1.0 + 0.30 * (self.trampoline as f64)
    }

    pub fn tap_launch_speed(self) -> f64 {
        let exp = self.tap_thrust.min(i32::MAX as u32) as i32;
        14.5 * 1.16_f64.powi(exp)
    }

    pub fn max_charge(self) -> u32 {
        BASE_MAX_CHARGE.saturating_add(self.pulse_charge)
    }

    pub fn impact_base_value(self) -> f64 {
        let exp = self.impact_value.min(i32::MAX as u32) as i32;
        (1.0 + self.impact_value as f64) * 1.28_f64.powi(exp)
    }

    pub fn auto_pulse_interval(self) -> f64 {
        if self.auto_pulse == 0 {
            return 0.0;
        }
        let exp = (self.auto_pulse - 1).min(i32::MAX as u32) as i32;
        (0.62 / 1.18_f64.powi(exp)).max(0.08)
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
                    let idle_v = self.trampoline_base_launch_speed();
                    let idle_h = (idle_v * idle_v) / (2.0 * GRAVITY);
                    let ret_pct = (self.trampoline_retention() * 100.0).round() as u32;
                    format!("Idle {} • {ret_pct}% keep", format_altitude(idle_h))
                }
            }
            UpgradeId::TapThrust => {
                let v = self.tap_launch_speed();
                let single_boost_height = (v * v) / (2.0 * GRAVITY);
                format!("+{} / pulse", format_altitude(single_boost_height))
            }
            UpgradeId::PulseCharge => {
                format!("{} boosts / bounce", self.max_charge())
            }
            UpgradeId::ImpactValue => {
                format!("{}x impact", format_number(self.impact_base_value()))
            }
            UpgradeId::AutoPulse => {
                if level == 0 {
                    "Unlock AFK Climb".to_string()
                } else {
                    let rate = 1.0 / self.auto_pulse_interval();
                    format!("{rate:.1} pulses/sec")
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
