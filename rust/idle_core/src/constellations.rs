//! Permanent Starlight Constellations (6 one-time build synergies unlocked with Starlight Shards
//! that persist across both Horizon Shifts and Cosmic Folds).

use serde::{Deserialize, Serialize};

use crate::format::format_number;

/// 6 permanent Starlight Constellations offering distinct active, idle, comet, slam, updraft, and ring synergies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ConstellationId {
    Lyra,
    Cygnus,
    Draco,
    Vela,
    Orion,
    Cassiopeia,
}

impl ConstellationId {
    pub const ALL: [ConstellationId; 6] = [
        ConstellationId::Lyra,
        ConstellationId::Cygnus,
        ConstellationId::Draco,
        ConstellationId::Vela,
        ConstellationId::Orion,
        ConstellationId::Cassiopeia,
    ];

    pub fn as_key(self) -> &'static str {
        match self {
            ConstellationId::Lyra => "lyra",
            ConstellationId::Cygnus => "cygnus",
            ConstellationId::Draco => "draco",
            ConstellationId::Vela => "vela",
            ConstellationId::Orion => "orion",
            ConstellationId::Cassiopeia => "cassiopeia",
        }
    }

    pub fn from_key(key: &str) -> Option<ConstellationId> {
        match key {
            "lyra" => Some(ConstellationId::Lyra),
            "cygnus" => Some(ConstellationId::Cygnus),
            "draco" => Some(ConstellationId::Draco),
            "vela" => Some(ConstellationId::Vela),
            "orion" => Some(ConstellationId::Orion),
            "cassiopeia" => Some(ConstellationId::Cassiopeia),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            ConstellationId::Lyra => "Lyra",
            ConstellationId::Cygnus => "Cygnus",
            ConstellationId::Draco => "Draco",
            ConstellationId::Vela => "Vela",
            ConstellationId::Orion => "Orion",
            ConstellationId::Cassiopeia => "Cassiopeia",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            ConstellationId::Lyra => "Pulse Cadence",
            ConstellationId::Cygnus => "Astral Magnet",
            ConstellationId::Draco => "Meteor Nova",
            ConstellationId::Vela => "Aurora Sails",
            ConstellationId::Orion => "Prism Chain",
            ConstellationId::Cassiopeia => "Echo Choir",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            ConstellationId::Lyra => {
                "Every 3rd Perfect Bounce triggers Harmonic Echo (+1 Charge refill & +40% Perfect Energy)."
            }
            ConstellationId::Cygnus => {
                "Automatically captures drifting Starlight Comets at 75% of their flight."
            }
            ConstellationId::Draco => {
                "Meteor Re-Entry Slams (1.5×+) gain +35% bonus Slam multiplier & +1 extra Bounce Streak."
            }
            ConstellationId::Vela => {
                "Doubles Aurora Updraft buoyant lift (56%) and grants 2.0× Updraft burst Energy."
            }
            ConstellationId::Orion => {
                "Crossing 4+ Sky Rings on one climb adds +25% landing Energy per 4 rings crossed."
            }
            ConstellationId::Cassiopeia => {
                "+25% Orbital Harvester Drone EPS and +25% Starlight Shards on every Horizon Shift."
            }
        }
    }

    pub fn cost_shards(self) -> u64 {
        match self {
            ConstellationId::Lyra => 5,
            ConstellationId::Cygnus => 12,
            ConstellationId::Draco => 24,
            ConstellationId::Vela => 45,
            ConstellationId::Orion => 90,
            ConstellationId::Cassiopeia => 180,
        }
    }
}

/// Read-only UI snapshot of a single Starlight Constellation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConstellationView {
    pub id: ConstellationId,
    pub key: &'static str,
    pub name: &'static str,
    pub subtitle: &'static str,
    pub description: &'static str,
    pub cost_shards: u64,
    pub cost_formatted: String,
    pub unlocked: bool,
    pub can_afford: bool,
}

impl ConstellationView {
    pub fn build(id: ConstellationId, unlocked: bool, shards: u64) -> Self {
        let cost = id.cost_shards();
        let can_afford = !unlocked && shards >= cost;
        Self {
            id,
            key: id.as_key(),
            name: id.name(),
            subtitle: id.subtitle(),
            description: id.description(),
            cost_shards: cost,
            cost_formatted: if unlocked {
                "UNLOCKED".to_string()
            } else {
                format!("{} ★", format_number(cost as f64))
            },
            unlocked,
            can_afford,
        }
    }
}
