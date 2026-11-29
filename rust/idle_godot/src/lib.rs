use godot::prelude::*;
use idle_core::{
    BallState, BounceEvent, ChamberMode, Simulation, UpgradeId, UpgradeView, format_number,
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
    /// Advances the simulation by `dt` seconds and returns bounce event dictionaries.
    #[func]
    pub fn step_sim(&mut self, dt: f64) -> Array<VarDictionary> {
        let output = self.sim.step(dt as f32);
        output.bounces.iter().map(bounce_to_dict).collect()
    }

    /// Triggers a harmonic tap shockwave at normalized `(x, y)` coordinates.
    #[func]
    pub fn tap(&mut self, x: f64, y: f64) -> VarDictionary {
        let ev = self.sim.tap(x as f32, y as f32);
        vdict! {
            "x" => f64::from(ev.x),
            "y" => f64::from(ev.y),
            "radius" => f64::from(ev.radius),
            "energy_gained" => ev.energy_gained,
            "energy_label" => format_gain_label(ev.energy_gained).as_str(),
        }
    }

    /// Attempts to purchase one level of the upgrade identified by `key`.
    #[func]
    pub fn buy_upgrade(&mut self, key: GString) -> bool {
        let Some(id) = UpgradeId::from_key(&key.to_string()) else {
            return false;
        };
        self.sim.buy_upgrade(id)
    }

    /// Returns snapshots of all balls currently in the chamber.
    #[func]
    pub fn get_balls(&self) -> Array<VarDictionary> {
        self.sim.balls().iter().map(ball_to_dict).collect()
    }

    /// Returns the number of active balls in the chamber.
    #[func]
    pub fn get_ball_count(&self) -> i64 {
        i64::try_from(self.sim.balls().len()).unwrap_or(i64::MAX)
    }

    /// Returns a dictionary containing HUD metrics and formatted labels.
    #[func]
    pub fn get_hud_snapshot(&self) -> VarDictionary {
        let energy = self.sim.energy();
        let total_energy = self.sim.total_energy();
        let energy_per_sec = self.sim.energy_per_sec();
        let bounce_value = self.sim.bounce_value();
        let chamber_mode = match self.sim.chamber_mode() {
            ChamberMode::VerticalBounce => "VerticalBounce",
        };
        let ceiling_y = self.sim.ceiling_y();

        vdict! {
            "energy" => energy,
            "energy_formatted" => format_number(energy).as_str(),
            "total_energy" => total_energy,
            "total_energy_formatted" => format_number(total_energy).as_str(),
            "energy_per_sec" => energy_per_sec,
            "eps_formatted" => format_rate(energy_per_sec).as_str(),
            "total_bounces" => i64::try_from(self.sim.total_bounces()).unwrap_or(i64::MAX),
            "ball_count" => self.get_ball_count(),
            "bounce_value" => bounce_value,
            "bounce_value_formatted" => format_number(bounce_value).as_str(),
            "chamber_mode" => chamber_mode,
            "trampoline_level" => i64::from(self.sim.trampoline_level()),
            "trampoline_flex" => f64::from(self.sim.trampoline_flex()),
            "trampoline_hit_x" => f64::from(self.sim.trampoline_hit_x()),
            "enclosure_level" => i64::from(self.sim.enclosure_level()),
            "has_ceiling" => ceiling_y.is_some(),
            "ceiling_y" => f64::from(ceiling_y.unwrap_or(-1.0)),
            "has_side_walls" => self.sim.has_side_walls(),
            "floor_y" => f64::from(self.sim.floor_y()),
            "box_left_x" => f64::from(self.sim.box_left_x()),
            "box_right_x" => f64::from(self.sim.box_right_x()),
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
}

fn bounce_to_dict(b: &BounceEvent) -> VarDictionary {
    vdict! {
        "ball_id" => i64::from(b.ball_id),
        "x" => f64::from(b.x),
        "y" => f64::from(b.y),
        "wall" => i64::from(b.wall.as_u8()),
        "energy_gained" => b.energy_gained,
        "energy_label" => format_gain_label(b.energy_gained).as_str(),
        "hue" => f64::from(b.hue),
        "speed_ratio" => f64::from(b.speed_ratio),
    }
}

fn ball_to_dict(ball: &BallState) -> VarDictionary {
    vdict! {
        "id" => i64::from(ball.id),
        "x" => f64::from(ball.x),
        "y" => f64::from(ball.y),
        "vx" => f64::from(ball.vx),
        "vy" => f64::from(ball.vy),
        "radius" => f64::from(ball.radius),
        "hue" => f64::from(ball.hue),
        "boost" => f64::from(ball.boost),
        "flash" => f64::from(ball.flash),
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
