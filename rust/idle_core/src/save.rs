//! Versioned JSON save/load schema and validation.

use serde::{Deserialize, Serialize};

use crate::physics::ChamberMode;

/// Current save schema version.
pub const SAVE_VERSION: u32 = 4;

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
    pub starlight_shards: u64,
    pub prestige_count: u32,
    pub warp_thrust: u32,
    pub starlight_yield: u32,
    pub hyper_core: u32,
    pub meteor_mastery: u32,
}

impl SaveData {
    /// Serializes this save payload to compact JSON.
    pub fn to_json(&self) -> Result<String, String> {
        serde_json::to_string(self).map_err(|err| format!("Failed to serialize save data: {err}"))
    }

    /// Parses JSON, rejects unsupported versions, and clamps unsafe values.
    pub fn from_json(json: &str) -> Result<Self, String> {
        let mut data: SaveData =
            serde_json::from_str(json).map_err(|err| format!("Invalid save JSON: {err}"))?;
        if data.version != SAVE_VERSION {
            return Err(format!("Unsupported save version: {}", data.version));
        }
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
    }
}

fn sanitize_non_negative_f64(value: f64) -> f64 {
    if value.is_finite() && value > 0.0 {
        value
    } else {
        0.0
    }
}
