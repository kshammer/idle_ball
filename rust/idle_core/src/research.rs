//! Real-time wall-clock Research Lab projects, 2-hour rotating Cosmic Events, and Overdrive boost.

use serde::{Deserialize, Serialize};

use crate::format::format_number;

/// Duration of each rotating Cosmic Event window (2 hours in real wall-clock time).
pub const COSMIC_EVENT_WINDOW_SECS: u64 = 7_200;
/// Maximum stackable Overdrive boost duration (8 hours).
pub const MAX_OVERDRIVE_SECS: f64 = 8.0 * 3600.0;
/// Energy multiplier while Overdrive boost is active.
pub const OVERDRIVE_ENERGY_MULT: f64 = 1.50;

/// Permanent real-time Research Lab projects that complete in wall-clock time (even offline).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ResearchId {
    CryoThrusters,
    OfflineVault,
    PrismMagnetics,
    StreakStabilizer,
    DroneOverclock,
    LabMultiplexer,
    HarmonicResonance,
    CapacitorTuning,
    WarpCooling,
    DeepSpaceTelemetry,
}

impl ResearchId {
    pub const ALL: [ResearchId; 10] = [
        ResearchId::CryoThrusters,
        ResearchId::OfflineVault,
        ResearchId::PrismMagnetics,
        ResearchId::StreakStabilizer,
        ResearchId::DroneOverclock,
        ResearchId::LabMultiplexer,
        ResearchId::HarmonicResonance,
        ResearchId::CapacitorTuning,
        ResearchId::WarpCooling,
        ResearchId::DeepSpaceTelemetry,
    ];

    pub fn as_key(self) -> &'static str {
        match self {
            ResearchId::CryoThrusters => "cryo_thrusters",
            ResearchId::OfflineVault => "offline_vault",
            ResearchId::PrismMagnetics => "prism_magnetics",
            ResearchId::StreakStabilizer => "streak_stabilizer",
            ResearchId::DroneOverclock => "drone_overclock",
            ResearchId::LabMultiplexer => "lab_multiplexer",
            ResearchId::HarmonicResonance => "harmonic_resonance",
            ResearchId::CapacitorTuning => "capacitor_tuning",
            ResearchId::WarpCooling => "warp_cooling",
            ResearchId::DeepSpaceTelemetry => "deep_space_telemetry",
        }
    }

    pub fn from_key(key: &str) -> Option<ResearchId> {
        match key {
            "cryo_thrusters" => Some(ResearchId::CryoThrusters),
            "offline_vault" => Some(ResearchId::OfflineVault),
            "prism_magnetics" => Some(ResearchId::PrismMagnetics),
            "streak_stabilizer" => Some(ResearchId::StreakStabilizer),
            "drone_overclock" => Some(ResearchId::DroneOverclock),
            "lab_multiplexer" => Some(ResearchId::LabMultiplexer),
            "harmonic_resonance" => Some(ResearchId::HarmonicResonance),
            "capacitor_tuning" => Some(ResearchId::CapacitorTuning),
            "warp_cooling" => Some(ResearchId::WarpCooling),
            "deep_space_telemetry" => Some(ResearchId::DeepSpaceTelemetry),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            ResearchId::CryoThrusters => "Cryo Thrusters",
            ResearchId::OfflineVault => "Offline Vault",
            ResearchId::PrismMagnetics => "Prism Magnetics",
            ResearchId::StreakStabilizer => "Streak Stabilizer",
            ResearchId::DroneOverclock => "Drone Overclock",
            ResearchId::LabMultiplexer => "Lab Multiplexer",
            ResearchId::HarmonicResonance => "Harmonic Resonance",
            ResearchId::CapacitorTuning => "Capacitor Tuning",
            ResearchId::WarpCooling => "Warp Cooling",
            ResearchId::DeepSpaceTelemetry => "Deep-Space Telemetry",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            ResearchId::CryoThrusters => "Permanently boosts all Tap & Rocket thrust by +25%.",
            ResearchId::OfflineVault => {
                "Extends Offline cap by +4h (to 12h) and +25% Offline rate."
            }
            ResearchId::PrismMagnetics => "+50% Sky Ring Energy and activates Golden Prism Rings.",
            ResearchId::StreakStabilizer => "Extends max Bounce Streak multiplier by +2.0x.",
            ResearchId::DroneOverclock => "Permanently boosts Orbital Harvester output by +80%.",
            ResearchId::LabMultiplexer => "Unlocks a 2nd simultaneous Research Lab slot.",
            ResearchId::HarmonicResonance => "+50% Energy from Perfect Bounces and Landings.",
            ResearchId::CapacitorTuning => "+35% Meteor Re-Entry Slam & Kinetic Capacitor power.",
            ResearchId::WarpCooling => "+40% Stage-2 & Stage-3 Warp burn thrust.",
            ResearchId::DeepSpaceTelemetry => {
                "+50% Starlight Shards earned on every Horizon Shift."
            }
        }
    }

    pub fn cost_energy(self) -> f64 {
        match self {
            ResearchId::CryoThrusters => 500.0,
            ResearchId::OfflineVault => 2_500.0,
            ResearchId::PrismMagnetics => 12_000.0,
            ResearchId::StreakStabilizer => 45_000.0,
            ResearchId::DroneOverclock => 180_000.0,
            ResearchId::LabMultiplexer => 500_000.0,
            ResearchId::HarmonicResonance => 2_000_000.0,
            ResearchId::CapacitorTuning => 12_000_000.0,
            ResearchId::WarpCooling => 80_000_000.0,
            ResearchId::DeepSpaceTelemetry => 500_000_000.0,
        }
    }

    /// Real wall-clock duration in seconds (`5m` -> `8h`).
    pub fn base_duration_secs(self) -> u64 {
        match self {
            ResearchId::CryoThrusters => 5 * 60,
            ResearchId::OfflineVault => 15 * 60,
            ResearchId::PrismMagnetics => 30 * 60,
            ResearchId::StreakStabilizer => 45 * 60,
            ResearchId::DroneOverclock => 60 * 60,
            ResearchId::LabMultiplexer => 90 * 60,
            ResearchId::HarmonicResonance => 2 * 3600,
            ResearchId::CapacitorTuning => 3 * 3600,
            ResearchId::WarpCooling => 5 * 3600,
            ResearchId::DeepSpaceTelemetry => 8 * 3600,
        }
    }
}

/// An in-progress real-time Research Lab project persisted by Unix start timestamp.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActiveResearch {
    pub id: ResearchId,
    pub started_unix_secs: u64,
    pub duration_secs: u64,
}

impl ActiveResearch {
    pub fn remaining_secs(self, now_unix_secs: u64) -> u64 {
        let elapsed = now_unix_secs.saturating_sub(self.started_unix_secs);
        self.duration_secs.saturating_sub(elapsed)
    }

    pub fn progress_frac(self, now_unix_secs: u64) -> f64 {
        if self.duration_secs == 0 {
            return 1.0;
        }
        let elapsed = now_unix_secs.saturating_sub(self.started_unix_secs) as f64;
        (elapsed / self.duration_secs as f64).clamp(0.0, 1.0)
    }

    pub fn is_complete(self, now_unix_secs: u64) -> bool {
        self.remaining_secs(now_unix_secs) == 0
    }
}

/// Emitted when a real-time Research Lab project finishes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResearchCompleteEvent {
    pub id: ResearchId,
    pub name: &'static str,
}

/// UI snapshot of a single Research Lab project.
#[derive(Debug, Clone, PartialEq)]
pub struct ResearchView {
    pub id: ResearchId,
    pub key: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub cost_energy: f64,
    pub cost_formatted: String,
    pub duration_formatted: String,
    pub remaining_secs: u64,
    pub remaining_formatted: String,
    pub progress_frac: f64,
    pub status: &'static str, // "locked" | "available" | "in_progress" | "completed"
    pub can_start: bool,
}

impl ResearchView {
    pub fn build(
        id: ResearchId,
        completed: bool,
        active: Option<ActiveResearch>,
        energy: f64,
        has_free_slot: bool,
        duration_scale: f64,
        now_unix_secs: u64,
    ) -> Self {
        let cost = id.cost_energy();
        let dur_secs = ((id.base_duration_secs() as f64) * duration_scale)
            .round()
            .max(10.0) as u64;
        let (status, remaining_secs, progress_frac, can_start) = if completed {
            ("completed", 0, 1.0, false)
        } else if let Some(act) = active {
            let rem = act.remaining_secs(now_unix_secs);
            ("in_progress", rem, act.progress_frac(now_unix_secs), false)
        } else {
            let ok = has_free_slot && energy.is_finite() && energy >= cost;
            (if ok { "available" } else { "locked" }, dur_secs, 0.0, ok)
        };

        Self {
            id,
            key: id.as_key(),
            name: id.name(),
            description: id.description(),
            cost_energy: cost,
            cost_formatted: format_number(cost),
            duration_formatted: format_duration_secs(dur_secs),
            remaining_secs,
            remaining_formatted: format_duration_secs(remaining_secs),
            progress_frac,
            status,
            can_start,
        }
    }
}

/// Calm rotating 2-hour world event giving each check-in session a fresh atmospheric modifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CosmicEventId {
    SolarWind,
    MeteorShower,
    PrismDrift,
    HarmonicTide,
}

impl CosmicEventId {
    pub fn for_timestamp(now_unix_secs: u64) -> (Self, u64) {
        let bucket = (now_unix_secs / COSMIC_EVENT_WINDOW_SECS) % 4;
        let rem = COSMIC_EVENT_WINDOW_SECS - (now_unix_secs % COSMIC_EVENT_WINDOW_SECS);
        let id = match bucket {
            0 => CosmicEventId::SolarWind,
            1 => CosmicEventId::MeteorShower,
            2 => CosmicEventId::PrismDrift,
            _ => CosmicEventId::HarmonicTide,
        };
        (id, rem)
    }

    pub fn name(self) -> &'static str {
        match self {
            CosmicEventId::SolarWind => "Solar Wind",
            CosmicEventId::MeteorShower => "Meteor Shower",
            CosmicEventId::PrismDrift => "Prism Drift",
            CosmicEventId::HarmonicTide => "Harmonic Tide",
        }
    }

    pub fn short_effect(self) -> &'static str {
        match self {
            CosmicEventId::SolarWind => "+35% Thrust",
            CosmicEventId::MeteorShower => "2.0x Slam Bonus",
            CosmicEventId::PrismDrift => "Extra Prism Rings",
            CosmicEventId::HarmonicTide => "+40% All Energy",
        }
    }

    pub fn thrust_mult(self) -> f64 {
        match self {
            CosmicEventId::SolarWind => 1.35,
            _ => 1.0,
        }
    }

    pub fn meteor_mult(self) -> f64 {
        match self {
            CosmicEventId::MeteorShower => 2.0,
            _ => 1.0,
        }
    }

    pub fn ring_energy_mult(self) -> f64 {
        match self {
            CosmicEventId::PrismDrift => 1.40,
            _ => 1.0,
        }
    }

    pub fn global_energy_mult(self) -> f64 {
        match self {
            CosmicEventId::HarmonicTide => 1.40,
            _ => 1.0,
        }
    }
}

/// Formats a duration in seconds cleanly for Lab timers, Cosmic Events, and Overdrive.
pub fn format_duration_secs(secs: u64) -> String {
    if secs >= 3600 {
        let hrs = secs / 3600;
        let mins = (secs % 3600) / 60;
        format!("{hrs}h {mins:02}m")
    } else if secs >= 60 {
        let mins = secs / 60;
        let rem = secs % 60;
        format!("{mins}m {rem:02}s")
    } else {
        format!("{secs}s")
    }
}
