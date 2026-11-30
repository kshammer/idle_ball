use godot::prelude::*;
use idle_core::{
    ChamberMode, LandingEvent, PeakEvent, PrestigeUpgradeId, PrestigeUpgradeView, PulseEvent,
    Simulation, UpgradeId, UpgradeView, ZoneUnlockEvent, format_altitude, format_number,
    format_rate,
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
    /// Advances the simulation by `dt` seconds and returns landing, peak, auto-pulse, and zone-unlock events.
    #[func]
    pub fn step_sim(&mut self, dt: f64) -> VarDictionary {
        let output = self.sim.step(dt as f32);
        let landings: Array<VarDictionary> = output.landings.iter().map(landing_to_dict).collect();
        let peaks: Array<VarDictionary> = output.peaks.iter().map(peak_to_dict).collect();
        let auto_pulses: Array<VarDictionary> =
            output.auto_pulses.iter().map(pulse_to_dict).collect();
        let zone_unlocks: Array<VarDictionary> = output
            .zone_unlocks
            .iter()
            .map(zone_unlock_to_dict)
            .collect();

        vdict! {
            "landings" => &landings,
            "peaks" => &peaks,
            "auto_pulses" => &auto_pulses,
            "zone_unlocks" => &zone_unlocks,
        }
    }

    /// Spends 1 Charge to boost the orb upward and award immediate pulse energy.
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
        let zone = self.sim.sky_zone();
        let next_zone = self.sim.next_sky_zone();
        let next_zone_alt_fmt =
            next_zone.map_or_else(String::new, |z| format_altitude(z.min_altitude));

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
            "trampoline_contact" => f64::from(orb.trampoline_contact),
            "squash_x" => f64::from(orb.squash_x),
            "rocket_burn_remaining" => f64::from(orb.rocket_burn_remaining),
            "rocket_burn_duration" => f64::from(orb.rocket_burn_duration),
            "meteor_intensity" => f64::from(orb.meteor_intensity),
            "booster_rocket_level" => i64::from(self.sim.booster_rocket_level()),
            "run_best_altitude" => self.sim.run_best_altitude(),
            "run_best_altitude_formatted" => format_altitude(self.sim.run_best_altitude()).as_str(),
            "zone_index" => zone.index as i64,
            "zone_name" => zone.name,
            "zone_multiplier" => zone.multiplier,
            "next_zone_name" => next_zone.map_or("", |z| z.name),
            "next_zone_altitude" => next_zone.map_or(-1.0, |z| z.min_altitude),
            "next_zone_altitude_formatted" => next_zone_alt_fmt.as_str(),
            "starlight_shards" => self.sim.starlight_shards() as i64,
            "starlight_shards_formatted" => format_number(self.sim.starlight_shards() as f64).as_str(),
            "prestige_count" => i64::from(self.sim.prestige_count()),
            "can_prestige" => self.sim.can_prestige(),
            "pending_prestige_shards" => self.sim.pending_prestige_shards() as i64,
            "pending_prestige_shards_formatted" => format_number(self.sim.pending_prestige_shards() as f64).as_str(),
            "prestige_min_altitude" => idle_core::PRESTIGE_MIN_ALTITUDE,
            "affordable_prestige_count" => i64::from(self.sim.affordable_prestige_count()),
            "total_store_notifications" => i64::from(
                self.sim.affordable_upgrade_count()
                    + self.sim.affordable_prestige_count()
                    + u32::from(self.sim.can_prestige()),
            ),
        }
    }

    /// Returns UI snapshot dictionaries for all upgrades in canonical order.
    #[func]
    pub fn get_upgrades(&self) -> Array<VarDictionary> {
        self.sim.upgrades().iter().map(upgrade_to_dict).collect()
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
        "meteor_multiplier" => landing.meteor_multiplier,
    }
}

fn zone_unlock_to_dict(zone: &ZoneUnlockEvent) -> VarDictionary {
    vdict! {
        "zone_index" => zone.zone_index as i64,
        "zone_name" => zone.zone_name,
        "multiplier" => zone.multiplier,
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

fn prestige_upgrade_to_dict(upgrade: &PrestigeUpgradeView) -> VarDictionary {
    vdict! {
        "key" => upgrade.key,
        "name" => upgrade.name,
        "description" => upgrade.description,
        "level" => i64::from(upgrade.level),
        "cost_shards" => upgrade.cost_shards as i64,
        "cost_formatted" => upgrade.cost_formatted.as_str(),
        "effect_label" => upgrade.effect_label.as_str(),
        "can_afford" => upgrade.can_afford,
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
