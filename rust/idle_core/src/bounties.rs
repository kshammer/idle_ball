//! Rotating short-session Cosmic Bounties for 5–15 minute check-ins, with deterministic
//! non-duplicate rolling, tier gating, every-3rd-bounty bonus, and permanent Bounty Mastery.

use serde::{Deserialize, Serialize};

use crate::format::{format_altitude, format_number};

/// Number of simultaneous active Cosmic Bounty contracts.
pub const ACTIVE_BOUNTY_SLOTS: usize = 3;
/// Initial deterministic LCG seed for rolling Cosmic Bounties.
pub const BOUNTY_RNG_SEED: u64 = 0xB007_1E50_C05A_u64;
/// Maximum permanent Bounty Mastery stacks (`+5%` each -> up to `+100%` / `2.0x`).
pub const MAX_BOUNTY_MASTERY_STACKS: u64 = 20;

/// Categories of rotating Cosmic Bounty contracts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BountyKind {
    LandBounces,
    CollectRings,
    PerfectBounces,
    CatchComets,
    MeteorSlams,
    ReachAltitude,
}

impl BountyKind {
    pub const ALL: [BountyKind; 6] = [
        BountyKind::LandBounces,
        BountyKind::CollectRings,
        BountyKind::PerfectBounces,
        BountyKind::CatchComets,
        BountyKind::MeteorSlams,
        BountyKind::ReachAltitude,
    ];

    pub fn as_key(self) -> &'static str {
        match self {
            BountyKind::LandBounces => "land_bounces",
            BountyKind::CollectRings => "collect_rings",
            BountyKind::PerfectBounces => "perfect_bounces",
            BountyKind::CatchComets => "catch_comets",
            BountyKind::MeteorSlams => "meteor_slams",
            BountyKind::ReachAltitude => "reach_altitude",
        }
    }

    pub fn reward_secs(self) -> f64 {
        match self {
            BountyKind::CatchComets | BountyKind::PerfectBounces => 60.0,
            _ => 45.0,
        }
    }
}

/// Snapshot of player progression used to gate and scale newly rolled Cosmic Bounties.
#[derive(Debug, Clone, Copy)]
pub struct BountyRollContext {
    pub lifetime_bounces: u64,
    pub best_altitude: f64,
    pub run_best_altitude: f64,
    pub trampoline_level: u32,
}

/// A single active Cosmic Bounty contract persisted in SaveData.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActiveBounty {
    pub id: u64,
    pub kind: BountyKind,
    pub target: f64,
    pub progress: f64,
    #[serde(default)]
    pub ready_notified: bool,
}

impl ActiveBounty {
    pub fn is_complete(&self) -> bool {
        self.target > 0.0 && self.progress + 1e-6 >= self.target
    }

    pub fn progress_frac(&self) -> f64 {
        if self.target <= 0.0 {
            1.0
        } else {
            (self.progress / self.target).clamp(0.0, 1.0)
        }
    }

    pub fn title(&self) -> String {
        match self.kind {
            BountyKind::LandBounces => format!("Land {} Bounces", self.target.round() as u64),
            BountyKind::CollectRings => format!("Cross {} Sky Rings", self.target.round() as u64),
            BountyKind::PerfectBounces => {
                format!("Land {} Perfect Bounces", self.target.round() as u64)
            }
            BountyKind::CatchComets => {
                let n = self.target.round() as u64;
                format!(
                    "Catch {} Starlight Comet{}",
                    n,
                    if n == 1 { "" } else { "s" }
                )
            }
            BountyKind::MeteorSlams => {
                format!("Land {} Meteor Slams (1.4×+)", self.target.round() as u64)
            }
            BountyKind::ReachAltitude => {
                format!("Reach {} on a Single Climb", format_altitude(self.target))
            }
        }
    }

    pub fn progress_label(&self) -> String {
        match self.kind {
            BountyKind::ReachAltitude => format!(
                "{} / {}",
                format_altitude(self.progress.min(self.target)),
                format_altitude(self.target)
            ),
            _ => {
                let tgt = self.target.round().max(1.0) as u64;
                let cur = (self.progress.floor().max(0.0) as u64).min(tgt);
                format!("{cur} / {tgt}")
            }
        }
    }

    pub fn view(&self, slot: usize, reward_energy: f64) -> BountyView {
        BountyView {
            slot,
            kind_key: self.kind.as_key(),
            title: self.title(),
            progress_label: self.progress_label(),
            progress_frac: self.progress_frac(),
            is_complete: self.is_complete(),
            reward_preview: format!("+{} ⚡", format_number(reward_energy)),
        }
    }
}

/// Emitted once when an active Cosmic Bounty transitions from incomplete to ready to claim.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BountyReadyEvent {
    pub slot: usize,
    pub title: String,
}

/// Read-only UI snapshot of an active Cosmic Bounty contract.
#[derive(Debug, Clone, PartialEq)]
pub struct BountyView {
    pub slot: usize,
    pub kind_key: &'static str,
    pub title: String,
    pub progress_label: String,
    pub progress_frac: f64,
    pub is_complete: bool,
    pub reward_preview: String,
}

/// Report returned by claiming a completed Cosmic Bounty.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BountyClaimReport {
    pub claimed: bool,
    pub slot: usize,
    pub energy_gained: f64,
    pub bonus_research_secs: u64,
    pub bonus_overdrive_secs: f64,
    pub bounties_completed_total: u64,
    pub summary: String,
}

/// Advances the deterministic LCG for Bounty rolling.
pub fn next_bounty_u64(state: &mut u64) -> u64 {
    *state = state
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    *state
}

/// Computes the permanent Bounty Mastery Energy multiplier (`1.00..=2.00`, +5% per 5 bounties).
pub fn bounty_mastery_multiplier(bounties_completed_total: u64) -> f64 {
    let stacks = (bounties_completed_total / 5).min(MAX_BOUNTY_MASTERY_STACKS);
    1.0 + (stacks as f64) * 0.05
}

/// Rolls a fresh non-duplicate Cosmic Bounty appropriate for the player's current progression.
pub fn roll_bounty(
    rng_state: &mut u64,
    next_id: &mut u64,
    ctx: BountyRollContext,
    existing_kinds: &[BountyKind],
) -> ActiveBounty {
    let mut pool = Vec::with_capacity(BountyKind::ALL.len());
    for kind in BountyKind::ALL {
        if existing_kinds.contains(&kind) {
            continue;
        }
        let unlocked = match kind {
            BountyKind::LandBounces | BountyKind::ReachAltitude => true,
            BountyKind::CollectRings => ctx.best_altitude >= 20.0,
            BountyKind::PerfectBounces => ctx.trampoline_level >= 1,
            BountyKind::CatchComets => ctx.lifetime_bounces >= 5,
            BountyKind::MeteorSlams => ctx.best_altitude >= 80.0,
        };
        if unlocked {
            pool.push(kind);
        }
    }

    // On a fresh save (< 3 strictly unlocked kinds), fill the 3rd slot without duplicates
    // using early-accessible contracts so all 3 slots stay unique and completable.
    if pool.is_empty() {
        for fallback in [
            BountyKind::CatchComets,
            BountyKind::CollectRings,
            BountyKind::PerfectBounces,
            BountyKind::MeteorSlams,
            BountyKind::LandBounces,
            BountyKind::ReachAltitude,
        ] {
            if !existing_kinds.contains(&fallback) {
                pool.push(fallback);
            }
        }
    }

    let idx = ((next_bounty_u64(rng_state) >> 16) as usize) % pool.len().max(1);
    let kind = pool.get(idx).copied().unwrap_or(BountyKind::LandBounces);
    let target = target_for_kind(kind, ctx);

    let id = *next_id;
    *next_id = next_id.saturating_add(1);

    ActiveBounty {
        id,
        kind,
        target,
        progress: 0.0,
        ready_notified: false,
    }
}

fn target_for_kind(kind: BountyKind, ctx: BountyRollContext) -> f64 {
    match kind {
        BountyKind::LandBounces => {
            if ctx.lifetime_bounces < 40 {
                10.0
            } else if ctx.lifetime_bounces < 200 {
                20.0
            } else {
                35.0
            }
        }
        BountyKind::CollectRings => {
            if ctx.best_altitude < 250.0 {
                5.0
            } else if ctx.best_altitude < 10_000.0 {
                10.0
            } else {
                18.0
            }
        }
        BountyKind::PerfectBounces => {
            if ctx.lifetime_bounces < 60 {
                3.0
            } else if ctx.lifetime_bounces < 250 {
                5.0
            } else {
                8.0
            }
        }
        BountyKind::CatchComets => {
            if ctx.lifetime_bounces < 120 {
                1.0
            } else {
                2.0
            }
        }
        BountyKind::MeteorSlams => {
            if ctx.best_altitude < 1_000.0 {
                3.0
            } else if ctx.best_altitude < 100_000.0 {
                6.0
            } else {
                10.0
            }
        }
        BountyKind::ReachAltitude => {
            let raw = (ctx.run_best_altitude.max(15.0) * 0.85).max(15.0);
            snap_nice_altitude(raw)
        }
    }
}

/// Snaps a raw altitude target to clean human-readable increments (`5m/25m/100m/500m/...`).
pub fn snap_nice_altitude(raw: f64) -> f64 {
    if !raw.is_finite() || raw <= 15.0 {
        return 15.0;
    }
    let step = if raw < 50.0 {
        5.0
    } else if raw < 250.0 {
        25.0
    } else if raw < 1_000.0 {
        100.0
    } else if raw < 10_000.0 {
        500.0
    } else if raw < 100_000.0 {
        5_000.0
    } else if raw < 1_000_000.0 {
        50_000.0
    } else {
        let mag = 10.0_f64.powf(raw.log10().floor() - 1.0);
        mag.max(100_000.0)
    };
    ((raw / step).floor() * step).max(15.0)
}
