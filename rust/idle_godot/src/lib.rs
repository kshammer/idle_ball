use godot::prelude::*;
use idle_core::{
    ChamberMode, LandingEvent, PeakEvent, PulseEvent, Simulation, UpgradeId, UpgradeView,
    format_altitude, format_number, format_rate,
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
    /// Advances the simulation by `dt` seconds and returns landing, peak, and auto-pulse events.
    #[func]
    pub fn step_sim(&mut self, dt: f64) -> VarDictionary {
        let output = self.sim.step(dt as f32);
        let landings: Array<VarDictionary> = output.landings.iter().map(landing_to_dict).collect();
        let peaks: Array<VarDictionary> = output.peaks.iter().map(peak_to_dict).collect();
        let auto_pulses: Array<VarDictionary> =
            output.auto_pulses.iter().map(pulse_to_dict).collect();

        vdict! {
            "landings" => &landings,
            "peaks" => &peaks,
            "auto_pulses" => &auto_pulses,
        }
    }

    /// Spends 1 Charge to boost the orb upward and award immediate pulse energy.
    #[func]
    pub fn tap(&mut self) -> VarDictionary {
        let ev = self.sim.tap();
        let mut dict = pulse_to_dict(&ev);
        dict.set("is_auto", ev.is_auto);
        dict
    }

    /// Attempts to purchase one level of the upgrade identified by `key`.
    #[func]
    pub fn buy_upgrade(&mut self, key: GString) -> bool {
        let Some(id) = UpgradeId::from_key(&key.to_string()) else {
            return false;
        };
        self.sim.buy_upgrade(id)
    }

    /// Returns a dictionary containing HUD metrics, orb state, and formatted labels.
    #[func]
    pub fn get_hud_snapshot(&self) -> VarDictionary {
        let orb = self.sim.orb();
        let energy = self.sim.energy();
        let total_energy = self.sim.total_energy();
        let energy_per_sec = self.sim.energy_per_sec();
        let chamber_mode = match self.sim.chamber_mode() {
            ChamberMode::SkyClimb => "SkyClimb",
        };

        vdict! {
            "energy" => energy,
            "energy_formatted" => format_number(energy).as_str(),
            "total_energy" => total_energy,
            "total_energy_formatted" => format_number(total_energy).as_str(),
            "energy_per_sec" => energy_per_sec,
            "eps_formatted" => format_rate(energy_per_sec).as_str(),
            "total_bounces" => i64::try_from(self.sim.total_bounces()).unwrap_or(i64::MAX),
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
            "trampoline_level" => i64::from(self.sim.trampoline_level()),
            "trampoline_flex" => f64::from(self.sim.trampoline_flex()),
            "auto_pulse_level" => i64::from(self.sim.auto_pulse_level()),
            "affordable_count" => i64::from(self.sim.affordable_upgrade_count()),
        }
    }

    /// Returns UI snapshot dictionaries for all upgrades in canonical order.
    #[func]
    pub fn get_upgrades(&self) -> Array<VarDictionary> {
        self.sim.upgrades().iter().map(upgrade_to_dict).collect()
    }

    /// Serializes the current simulation state to versioned JSON.
    #[func]
    pub fn save_json(&self) -> GString {
        GString::from(&self.sim.to_save_json().unwrap_or_default())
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
        "effect_label" => upgrade.effect_label.as_str(),
        "can_afford" => upgrade.can_afford,
        "is_maxed" => upgrade.is_maxed,
        "is_unlock" => upgrade.is_unlock,
    }
}

/// Formats an energy gain magnitude without a leading `+`.
///
/// Values strictly below `10.0` with a non-zero tenth place display one decimal
/// place (e.g. `2.5`); whole numbers and larger values delegate to `format_number`.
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
