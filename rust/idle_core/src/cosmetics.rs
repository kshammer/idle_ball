//! Earned lo-fi pastel Orb Skins and Harmonic Trail Styles (pure cosmetic customization,
//! all unlocked automatically when Cosmic Supporter Pack is owned).

use serde::{Deserialize, Serialize};

/// 6 calm lo-fi pastel Orb Skins earned through gameplay progression.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OrbSkinId {
    #[default]
    VaporPulse,
    SakuraBloom,
    PrismFacet,
    SolarHalo,
    VoidEclipse,
    AstralCrown,
}

impl OrbSkinId {
    pub const ALL: [OrbSkinId; 6] = [
        OrbSkinId::VaporPulse,
        OrbSkinId::SakuraBloom,
        OrbSkinId::PrismFacet,
        OrbSkinId::SolarHalo,
        OrbSkinId::VoidEclipse,
        OrbSkinId::AstralCrown,
    ];

    pub fn as_key(self) -> &'static str {
        match self {
            OrbSkinId::VaporPulse => "vapor_pulse",
            OrbSkinId::SakuraBloom => "sakura_bloom",
            OrbSkinId::PrismFacet => "prism_facet",
            OrbSkinId::SolarHalo => "solar_halo",
            OrbSkinId::VoidEclipse => "void_eclipse",
            OrbSkinId::AstralCrown => "astral_crown",
        }
    }

    pub fn from_key(key: &str) -> Option<OrbSkinId> {
        match key {
            "vapor_pulse" => Some(OrbSkinId::VaporPulse),
            "sakura_bloom" => Some(OrbSkinId::SakuraBloom),
            "prism_facet" => Some(OrbSkinId::PrismFacet),
            "solar_halo" => Some(OrbSkinId::SolarHalo),
            "void_eclipse" => Some(OrbSkinId::VoidEclipse),
            "astral_crown" => Some(OrbSkinId::AstralCrown),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            OrbSkinId::VaporPulse => "Vapor Pulse",
            OrbSkinId::SakuraBloom => "Sakura Bloom",
            OrbSkinId::PrismFacet => "Prism Facet",
            OrbSkinId::SolarHalo => "Solar Halo",
            OrbSkinId::VoidEclipse => "Void Eclipse",
            OrbSkinId::AstralCrown => "Astral Crown",
        }
    }

    pub fn unlock_hint(self) -> &'static str {
        match self {
            OrbSkinId::VaporPulse => "Default",
            OrbSkinId::SakuraBloom => "100m Best Alt",
            OrbSkinId::PrismFacet => "25 Sky Rings",
            OrbSkinId::SolarHalo => "15 Perfects / 5 Bounties",
            OrbSkinId::VoidEclipse => "1 Cosmic Fold",
            OrbSkinId::AstralCrown => "Beacon I / Daily Mastery",
        }
    }

    pub fn is_unlocked(self, ctx: CosmeticUnlockContext) -> bool {
        if ctx.supporter_pack_owned {
            return true;
        }
        match self {
            OrbSkinId::VaporPulse => true,
            OrbSkinId::SakuraBloom => ctx.best_altitude >= 100.0,
            OrbSkinId::PrismFacet => ctx.total_rings_collected >= 25,
            OrbSkinId::SolarHalo => {
                ctx.perfect_bounces_total >= 15 || ctx.bounties_completed_total >= 5
            }
            OrbSkinId::VoidEclipse => ctx.cosmic_fold_count >= 1,
            OrbSkinId::AstralCrown => ctx.astral_beacon_stage >= 1 || ctx.daily_mastery_stacks >= 1,
        }
    }
}

/// 4 calm lo-fi pastel Harmonic Trail Styles earned through gameplay progression.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TrailStyleId {
    #[default]
    SilkRibbon,
    StarlightBeads,
    PrismHelix,
    NebulaMist,
}

impl TrailStyleId {
    pub const ALL: [TrailStyleId; 4] = [
        TrailStyleId::SilkRibbon,
        TrailStyleId::StarlightBeads,
        TrailStyleId::PrismHelix,
        TrailStyleId::NebulaMist,
    ];

    pub fn as_key(self) -> &'static str {
        match self {
            TrailStyleId::SilkRibbon => "silk_ribbon",
            TrailStyleId::StarlightBeads => "starlight_beads",
            TrailStyleId::PrismHelix => "prism_helix",
            TrailStyleId::NebulaMist => "nebula_mist",
        }
    }

    pub fn from_key(key: &str) -> Option<TrailStyleId> {
        match key {
            "silk_ribbon" => Some(TrailStyleId::SilkRibbon),
            "starlight_beads" => Some(TrailStyleId::StarlightBeads),
            "prism_helix" => Some(TrailStyleId::PrismHelix),
            "nebula_mist" => Some(TrailStyleId::NebulaMist),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            TrailStyleId::SilkRibbon => "Silk Ribbon",
            TrailStyleId::StarlightBeads => "Starlight Beads",
            TrailStyleId::PrismHelix => "Prism Helix",
            TrailStyleId::NebulaMist => "Nebula Mist",
        }
    }

    pub fn unlock_hint(self) -> &'static str {
        match self {
            TrailStyleId::SilkRibbon => "Default",
            TrailStyleId::StarlightBeads => "25 Lifetime Bounces",
            TrailStyleId::PrismHelix => "1 Horizon Shift",
            TrailStyleId::NebulaMist => "1 Cosmic Challenge",
        }
    }

    pub fn is_unlocked(self, ctx: CosmeticUnlockContext) -> bool {
        if ctx.supporter_pack_owned {
            return true;
        }
        match self {
            TrailStyleId::SilkRibbon => true,
            TrailStyleId::StarlightBeads => ctx.lifetime_bounces >= 25,
            TrailStyleId::PrismHelix => ctx.lifetime_prestiges >= 1,
            TrailStyleId::NebulaMist => ctx.completed_challenge_count >= 1,
        }
    }
}

/// Read-only progression snapshot used to evaluate Orb Skin & Trail Style unlocks.
#[derive(Debug, Clone, Copy)]
pub struct CosmeticUnlockContext {
    pub best_altitude: f64,
    pub total_rings_collected: u64,
    pub perfect_bounces_total: u64,
    pub bounties_completed_total: u64,
    pub cosmic_fold_count: u32,
    pub astral_beacon_stage: u32,
    pub daily_mastery_stacks: u32,
    pub lifetime_bounces: u64,
    pub lifetime_prestiges: u32,
    pub completed_challenge_count: usize,
    pub supporter_pack_owned: bool,
}

/// UI snapshot of an Orb Skin option.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrbSkinView {
    pub id: OrbSkinId,
    pub key: &'static str,
    pub name: &'static str,
    pub unlock_hint: &'static str,
    pub unlocked: bool,
    pub equipped: bool,
}

/// UI snapshot of a Trail Style option.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrailStyleView {
    pub id: TrailStyleId,
    pub key: &'static str,
    pub name: &'static str,
    pub unlock_hint: &'static str,
    pub unlocked: bool,
    pub equipped: bool,
}
