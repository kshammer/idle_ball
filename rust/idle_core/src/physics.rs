//! Unlimited-sky vertical gravity-bounce physics (real meters), coupled elastic trampoline
//! repeat-bounce, Kinetic Capacitor slingshot, Stage-1/2/3 booster burns, floating Sky Rings &
//! Golden Prism Rings, meteor re-entry slam, and sky zone unlocks.

use serde::{Deserialize, Serialize};

use crate::bounties::BountyReadyEvent;
use crate::economy::{
    BASE_MAX_CHARGE, MilestoneUnlockEvent, STAGE_THREE_TRIGGER_ALTITUDE,
    STAGE_TWO_TRIGGER_ALTITUDE, UpgradeId, next_sky_zone, sky_zone_for_altitude,
};
use crate::endgame::ChallengeCompleteEvent;
use crate::research::CometCollectEvent;

/// Base downward gravitational acceleration in meters per second squared.
/// Tuned brisk (55.5 m/s^2) and symmetric so both falling and trampoline launch feel fast,
/// matched, and energetic without uneven sluggish rebounds.
pub const GRAVITY: f64 = 55.5;
/// Symmetric descent gravity multiplier (`1.0`) so impact speed and rebound launch speed match cleanly.
pub const DESCENT_GRAVITY_MULTIPLIER: f64 = 1.0;
/// Reference peak altitude (meters) where atmospheric/gravity resistance begins scaling `arc_gravity`.
pub const GRAVITY_SCALE_REF_ALTITUDE: f64 = 110.0;
/// Sub-linear exponent (`0.70`) creating tangible altitude resistance cliffs between tiers while keeping km+ arcs brisk.
pub const GRAVITY_SCALE_EXPONENT: f64 = 0.70;
/// Base duration (seconds) of the coupled harmonic trampoline compression-and-launch contact.
/// Scales smoothly up to `TRAMPOLINE_MAX_CONTACT_DURATION` on faster impacts for deep elastic stretch.
pub const TRAMPOLINE_CONTACT_DURATION: f32 = 0.085;
/// Maximum coupled contact duration (seconds) on high-speed impacts.
pub const TRAMPOLINE_MAX_CONTACT_DURATION: f32 = 0.148;
/// Post-release grace window (seconds) where tapping right off the trampoline still scores a Perfect Bounce.
pub const PERFECT_RELEASE_GRACE_SEC: f32 = 0.140;
/// Pre-impact input buffer window (seconds) where tapping just before trampoline touchdown arms an automatic Perfect Bounce.
pub const PERFECT_PRE_IMPACT_BUFFER_SEC: f32 = 0.085;

/// Altitudes (meters) of 6 fixed atmospheric Aurora Thermal Updraft bands `(min_alt, max_alt)`.
/// While climbing (`velocity_y > 0.0`) inside a band, buoyant lift gently extends the apex and
/// awards a once-per-band-per-arc Energy burst.
pub const AURORA_UPDRAFT_BANDS: [(f64, f64); 6] = [
    (38.0, 54.0),
    (175.0, 225.0),
    (680.0, 850.0),
    (4_200.0, 5_400.0),
    (42_000.0, 56_000.0),
    (450_000.0, 620_000.0),
];

/// Returns the Aurora Updraft band index containing `altitude`, if any.
pub fn updraft_band_at(altitude: f64) -> Option<usize> {
    AURORA_UPDRAFT_BANDS
        .iter()
        .position(|&(min_alt, max_alt)| altitude >= min_alt && altitude <= max_alt)
}

/// Altitudes (meters) of calm floating Sky Rings that refill Charge and award burst Energy per arc.
pub const SKY_RING_ALTITUDES: [f64; 16] = [
    25.0,
    65.0,
    140.0,
    300.0,
    700.0,
    1_600.0,
    4_000.0,
    10_000.0,
    28_000.0,
    80_000.0,
    250_000.0,
    1_000_000.0,
    5_000_000.0,
    25_000_000.0,
    100_000_000.0,
    1_000_000_000.0,
];

/// Returns whether ring `index` is a Golden Prism Ring when `ring_resonance_level >= 1`.
pub fn is_prism_ring_index(index: usize, ring_resonance_level: u32) -> bool {
    ring_resonance_level >= 1 && index >= 2 && (index - 2).is_multiple_of(3)
}

/// Returns symmetric constant-per-arc downward gravitational acceleration (`m/s^2`) for a bounce
/// reaching `peak_altitude` meters.
pub fn arc_gravity_for_peak(peak_altitude: f64) -> f64 {
    if !peak_altitude.is_finite() || peak_altitude <= 0.0 {
        return GRAVITY;
    }
    GRAVITY * (1.0 + (peak_altitude / GRAVITY_SCALE_REF_ALTITUDE).powf(GRAVITY_SCALE_EXPONENT))
}

/// Exact ground launch speed (`m/s`) required to reach `peak_altitude` under `arc_gravity_for_peak`.
pub fn launch_speed_for_peak_altitude(peak_altitude: f64) -> f64 {
    if !peak_altitude.is_finite() || peak_altitude <= 0.0 {
        return 0.0;
    }
    let g = arc_gravity_for_peak(peak_altitude);
    (2.0 * g * peak_altitude).sqrt()
}

/// Exact peak altitude (meters) reached from ground launch speed `v` under `arc_gravity_for_peak`.
pub fn peak_altitude_for_launch_speed(launch_speed: f64) -> f64 {
    if !launch_speed.is_finite() || launch_speed <= 0.0 {
        return 0.0;
    }
    let target = (launch_speed * launch_speed) / (2.0 * GRAVITY);
    let r = GRAVITY_SCALE_REF_ALTITUDE;
    let p = GRAVITY_SCALE_EXPONENT;
    let p1 = p + 1.0;

    let asymp = (target * r.powf(p)).powf(1.0 / p1);
    let mut h = target.min(asymp).max(1e-9);
    for _ in 0..16 {
        let ratio_p = (h / r).powf(p);
        let f = h * (1.0 + ratio_p) - target;
        let df = 1.0 + p1 * ratio_p;
        let step = f / df;
        h = (h - step).max(1e-12);
        if step.abs() <= 1e-12 * h.max(1.0) {
            break;
        }
    }
    h
}

const MAX_GRAVITY_SUBSTEP: f64 = 1.0 / 120.0;
const SPRING_STIFFNESS: f32 = 230.0;
const SPRING_DAMPING: f32 = 7.2;
const MAX_SPRING_SUBSTEP: f32 = 0.005;
const MIN_REBOUND_HEIGHT_M: f64 = 0.45;
const FLOOR_NATURAL_BOUNCE_RETENTION: f64 = 0.22;
const FLOOR_NATURAL_BOUNCE_MAX_HEIGHT_M: f64 = 4.5;
const ROCKET_THROTTLE_TAIL: f32 = 0.16;

/// Chamber physics mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChamberMode {
    SkyClimb,
}

/// Snapshot of the hero orb in vertical meter space (`altitude >= 0.0`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OrbState {
    pub altitude: f64,
    pub velocity_y: f64,
    pub charge: f64,
    pub max_charge: u32,
    pub current_peak: f64,
    pub best_altitude: f64,
    pub flash: f32,
    pub boost: f32,
    pub trampoline_contact: f32,
    pub squash_x: f32,
    pub rocket_burn_remaining: f32,
    pub rocket_burn_duration: f32,
    pub stage_two_active: bool,
    pub stage_three_active: bool,
    pub meteor_intensity: f32,
    pub in_updraft: bool,
}

impl Default for OrbState {
    fn default() -> Self {
        Self {
            altitude: 0.0,
            velocity_y: 0.0,
            charge: BASE_MAX_CHARGE as f64,
            max_charge: BASE_MAX_CHARGE,
            current_peak: 0.0,
            best_altitude: 0.0,
            flash: 0.0,
            boost: 0.0,
            trampoline_contact: 0.0,
            squash_x: 1.0,
            rocket_burn_remaining: 0.0,
            rocket_burn_duration: 0.0,
            stage_two_active: false,
            stage_three_active: false,
            meteor_intensity: 0.0,
            in_updraft: false,
        }
    }
}

/// Internal coupled elastic contact state while the orb compresses and launches off the trampoline.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct TrampolineContactState {
    pub elapsed: f32,
    pub duration: f32,
    pub dip_amp: f32,
    pub launch_vy: f64,
    pub launch_gravity: f64,
    pub ignite_rocket: bool,
    pub rocket_burn_duration: f32,
}

impl TrampolineContactState {
    pub fn is_active(self) -> bool {
        self.duration > 0.0
    }
}

/// Read-only view of a floating Sky Ring (or Golden Prism Ring) in meter space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SkyRingView {
    pub index: usize,
    pub altitude: f64,
    pub collected: bool,
    pub is_prism: bool,
}

/// Emitted when the orb flies through a floating Sky Ring.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RingCollectEvent {
    pub ring_index: usize,
    pub altitude: f64,
    pub energy_gained: f64,
    pub charge_refilled: bool,
    pub is_prism: bool,
}

/// Emitted when the orb lands back on the floor or trampoline (`altitude == 0.0`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LandingEvent {
    pub peak_altitude: f64,
    pub energy_gained: f64,
    pub used_trampoline: bool,
    pub impact_speed: f64,
    pub meteor_multiplier: f64,
    pub capacitor_boost_pct: u32,
}

/// Emitted when the orb reaches an apex (`>= 1.0m`) on a climb arc.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PeakEvent {
    pub altitude: f64,
    pub is_new_record: bool,
}

/// Emitted on a manual tap or automatic thruster pulse.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PulseEvent {
    pub altitude: f64,
    pub energy_gained: f64,
    pub is_auto: bool,
    pub is_perfect: bool,
    pub charge_remaining: f64,
    pub succeeded: bool,
}

/// Emitted once per Aurora Updraft band per climb arc when ascending into the band.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UpdraftEvent {
    pub band_index: usize,
    pub altitude: f64,
    pub energy_gained: f64,
}

/// Emitted when the orb climbs into a higher Sky Zone for the first time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ZoneUnlockEvent {
    pub zone_index: usize,
    pub zone_name: &'static str,
    pub multiplier: f64,
}

/// Result of advancing the simulation by one frame.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StepOutput {
    pub landings: Vec<LandingEvent>,
    pub peaks: Vec<PeakEvent>,
    pub auto_pulses: Vec<PulseEvent>,
    pub triggered_pulses: Vec<PulseEvent>,
    pub zone_unlocks: Vec<ZoneUnlockEvent>,
    pub rings: Vec<RingCollectEvent>,
    pub updrafts: Vec<UpdraftEvent>,
    pub auto_collected_comets: Vec<CometCollectEvent>,
    pub milestones: Vec<MilestoneUnlockEvent>,
    pub challenges_completed: Vec<ChallengeCompleteEvent>,
    pub bounties_ready: Vec<BountyReadyEvent>,
    pub auto_bought: Vec<UpgradeId>,
    pub rocket_ignited: bool,
    pub stage_two_ignited: bool,
    pub stage_three_ignited: bool,
}

/// Frame parameters for the vertical sky-climb physics step.
#[derive(Debug, Clone, Copy)]
pub(crate) struct SkyClimbParams {
    pub trampoline_level: u32,
    pub trampoline_retention: f64,
    pub trampoline_multiplier: f64,
    pub impact_base_value: f64,
    pub booster_rocket_level: u32,
    pub rocket_accel: f64,
    pub rocket_burn_duration: f32,
    pub stage_two_level: u32,
    pub stage_two_accel: f64,
    pub stage_two_burn_duration: f32,
    pub kinetic_capacitor_boost: f64,
    pub stage_three_level: u32,
    pub stage_three_accel: f64,
    pub stage_three_burn_duration: f32,
    pub ring_resonance_level: u32,
    pub ring_resonance_per_ring: f64,
    pub prism_rings_enabled: bool,
    pub ring_energy_multiplier: f64,
    pub landing_energy_multiplier: f64,
    pub global_energy_multiplier: f64,
    pub gravity_multiplier: f64,
    pub core_meteor_bonus_mult: f64,
    pub prestige_energy_multiplier: f64,
    pub milestone_energy_multiplier: f64,
    pub combo_multiplier: f64,
    pub meteor_mastery_level: u32,
    pub updraft_lift_frac: f64,
    pub updraft_energy_mult: f64,
    pub draco_meteor_nova: bool,
    pub orion_prism_chain: bool,
}

/// Mutable physics-loop state bundled cleanly for `step_sky_climb`.
pub(crate) struct SkyClimbRuntime<'a> {
    pub arc_gravity: &'a mut f64,
    pub contact: &'a mut TrampolineContactState,
    pub perfect_grace_remaining: &'a mut f32,
    pub bounce_streak: &'a mut u32,
    pub best_streak: &'a mut u32,
    pub peak_emitted_this_arc: &'a mut bool,
    pub arc_beat_record: &'a mut bool,
    pub stage_two_fired_this_arc: &'a mut bool,
    pub stage_three_fired_this_arc: &'a mut bool,
    pub collected_rings: &'a mut [bool; SKY_RING_ALTITUDES.len()],
    pub rings_collected_this_arc: &'a mut u32,
    pub entered_updrafts: &'a mut [bool; AURORA_UPDRAFT_BANDS.len()],
    pub trampoline_flex: &'a mut f32,
    pub trampoline_flex_vel: &'a mut f32,
    pub peak_meteor_intensity: &'a mut f32,
    pub highest_zone_index: &'a mut usize,
}

/// Internal per-step physics return bundle.
pub(crate) struct PhysicsStepEvents {
    pub landings: Vec<LandingEvent>,
    pub peaks: Vec<PeakEvent>,
    pub zone_unlocks: Vec<ZoneUnlockEvent>,
    pub rings: Vec<RingCollectEvent>,
    pub updrafts: Vec<UpdraftEvent>,
    pub rocket_ignited: bool,
    pub stage_two_ignited: bool,
    pub stage_three_ignited: bool,
}

/// Immediately releases an active coupled trampoline contact into upward flight.
pub(crate) fn release_trampoline_contact(
    orb: &mut OrbState,
    contact: &mut TrampolineContactState,
    arc_gravity: &mut f64,
    trampoline_flex: &mut f32,
    trampoline_flex_vel: &mut f32,
    perfect_boost: bool,
) -> bool {
    if !contact.is_active() {
        return false;
    }
    let released = *contact;
    *contact = TrampolineContactState::default();

    orb.trampoline_contact = 0.0;
    orb.altitude = 0.0;
    let boost_mult = if perfect_boost { 1.28 } else { 1.0 };
    let vy = released.launch_vy * boost_mult;
    orb.velocity_y = vy;
    if perfect_boost {
        let boosted_peak = peak_altitude_for_launch_speed(vy);
        *arc_gravity = arc_gravity_for_peak(boosted_peak).max(GRAVITY);
    } else {
        *arc_gravity = released.launch_gravity.max(GRAVITY);
    }
    orb.squash_x = if perfect_boost { 0.62 } else { 0.68 };

    *trampoline_flex = 0.0;
    *trampoline_flex_vel = -released.dip_amp * (if perfect_boost { 21.0 } else { 16.5 });

    let mut rocket_ignited = false;
    if released.ignite_rocket && released.rocket_burn_duration > 0.0 {
        orb.rocket_burn_remaining = released.rocket_burn_duration;
        orb.rocket_burn_duration = released.rocket_burn_duration;
        orb.stage_two_active = false;
        orb.stage_three_active = false;
        rocket_ignited = true;
    }
    rocket_ignited
}

/// Integrates symmetric parabolic gravity, Stage-1/2/3 burns, Sky Rings / Golden Prism Rings,
/// Kinetic Capacitor slingshots, meteor re-entry, apex/landing detection, and coupled trampoline rebound.
pub(crate) fn step_sky_climb(
    orb: &mut OrbState,
    dt: f32,
    params: SkyClimbParams,
    rt: SkyClimbRuntime<'_>,
) -> PhysicsStepEvents {
    let boost_decay = (-2.2 * dt).exp();
    orb.boost *= boost_decay;
    if orb.boost < 0.005 {
        orb.boost = 0.0;
    }
    orb.flash = (orb.flash - 3.5 * dt).max(0.0);
    *rt.perfect_grace_remaining = (*rt.perfect_grace_remaining - dt).max(0.0);

    let mut events = PhysicsStepEvents {
        landings: Vec::new(),
        peaks: Vec::new(),
        zone_unlocks: Vec::new(),
        rings: Vec::new(),
        updrafts: Vec::new(),
        rocket_ignited: false,
        stage_two_ignited: false,
        stage_three_ignited: false,
    };

    let is_resting = !rt.contact.is_active()
        && orb.altitude <= 0.0
        && orb.velocity_y <= 0.0
        && orb.rocket_burn_remaining <= 0.0;

    if is_resting {
        orb.altitude = 0.0;
        orb.velocity_y = 0.0;
        orb.trampoline_contact = 0.0;
        orb.meteor_intensity = 0.0;
        orb.stage_two_active = false;
        orb.stage_three_active = false;
        orb.in_updraft = false;
        *rt.arc_gravity = GRAVITY;
        *rt.bounce_streak = 0;
        relax_squash_toward(orb, 1.0, dt);
    } else {
        let substeps = ((dt as f64) / MAX_GRAVITY_SUBSTEP).ceil().max(1.0) as u32;
        let sub_dt = (dt as f64) / (substeps as f64);

        for _ in 0..substeps {
            let mut step_dt = sub_dt;

            // 1. Coupled elastic trampoline compression-and-launch contact (~68ms harmonic half-sine)
            if rt.contact.is_active() {
                rt.contact.elapsed += step_dt as f32;
                if rt.contact.elapsed < rt.contact.duration {
                    let frac = (rt.contact.elapsed / rt.contact.duration).clamp(0.0, 1.0);
                    let flex = rt.contact.dip_amp * (frac * std::f32::consts::PI).sin();
                    orb.altitude = 0.0;
                    orb.velocity_y = 0.0;
                    orb.trampoline_contact = flex;
                    orb.squash_x = 1.0 + 0.30 * flex;
                    *rt.trampoline_flex = flex;
                    *rt.trampoline_flex_vel = 0.0;
                    decay_meteor_intensity(orb, step_dt as f32);
                    continue;
                } else {
                    let leftover = (rt.contact.elapsed - rt.contact.duration).max(0.0) as f64;
                    let ignited = release_trampoline_contact(
                        orb,
                        rt.contact,
                        rt.arc_gravity,
                        rt.trampoline_flex,
                        rt.trampoline_flex_vel,
                        false,
                    );
                    if ignited {
                        events.rocket_ignited = true;
                    }
                    *rt.perfect_grace_remaining = PERFECT_RELEASE_GRACE_SEC;
                    if leftover <= 1e-6 {
                        continue;
                    }
                    step_dt = leftover;
                }
            }

            if orb.altitude <= 0.0 && orb.velocity_y <= 0.0 && orb.rocket_burn_remaining <= 0.0 {
                orb.altitude = 0.0;
                orb.velocity_y = 0.0;
                orb.trampoline_contact = 0.0;
                orb.meteor_intensity = 0.0;
                orb.stage_two_active = false;
                orb.stage_three_active = false;
                *rt.arc_gravity = GRAVITY;
                *rt.bounce_streak = 0;
                relax_squash_toward(orb, 1.0, step_dt as f32);
                break;
            }

            orb.trampoline_contact = 0.0;
            let prev_alt = orb.altitude;

            // Automatic Stage-3 Warp Core burn past 25km (once per arc)
            if params.stage_three_level >= 1
                && !*rt.stage_three_fired_this_arc
                && orb.velocity_y > 0.0
                && orb.altitude >= STAGE_THREE_TRIGGER_ALTITUDE
                && orb.rocket_burn_remaining <= 0.0
                && params.stage_three_burn_duration > 0.0
            {
                *rt.stage_three_fired_this_arc = true;
                orb.rocket_burn_remaining = params.stage_three_burn_duration;
                orb.rocket_burn_duration = params.stage_three_burn_duration;
                orb.stage_two_active = false;
                orb.stage_three_active = true;
                events.stage_three_ignited = true;
            }
            // Automatic Stage-2 Ignition past 500m (once per arc)
            else if params.stage_two_level >= 1
                && !*rt.stage_two_fired_this_arc
                && orb.velocity_y > 0.0
                && orb.altitude >= STAGE_TWO_TRIGGER_ALTITUDE
                && orb.rocket_burn_remaining <= 0.0
                && params.stage_two_burn_duration > 0.0
            {
                *rt.stage_two_fired_this_arc = true;
                orb.rocket_burn_remaining = params.stage_two_burn_duration;
                orb.rocket_burn_duration = params.stage_two_burn_duration;
                orb.stage_two_active = true;
                orb.stage_three_active = false;
                events.stage_two_ignited = true;
            }

            // 2. Smooth-throttle Booster Rocket / Stage-2 / Stage-3 Warp burn
            if orb.rocket_burn_remaining > 0.0 {
                let rem = orb.rocket_burn_remaining;
                orb.rocket_burn_remaining = (rem - step_dt as f32).max(0.0);

                let throttle = if rem < ROCKET_THROTTLE_TAIL {
                    let t = (rem / ROCKET_THROTTLE_TAIL).clamp(0.0, 1.0) as f64;
                    t * t * (3.0 - 2.0 * t)
                } else {
                    1.0
                };
                let active_accel = if orb.stage_three_active {
                    params.stage_three_accel
                } else if orb.stage_two_active {
                    params.stage_two_accel
                } else {
                    params.rocket_accel
                };
                let g = (*rt.arc_gravity).max(GRAVITY);
                let net_accel = throttle * (g + active_accel) - g;

                let prev_vy = orb.velocity_y;
                orb.altitude =
                    (orb.altitude + prev_vy * step_dt + 0.5 * net_accel * step_dt * step_dt)
                        .max(0.0);
                orb.velocity_y = prev_vy + net_accel * step_dt;
                if orb.rocket_burn_remaining <= 0.0 {
                    orb.stage_two_active = false;
                    orb.stage_three_active = false;
                }

                orb.current_peak = orb.current_peak.max(orb.altitude);
                if orb.current_peak > orb.best_altitude {
                    orb.best_altitude = orb.current_peak;
                    *rt.arc_beat_record = true;
                }

                let projected_peak = orb.altitude + (orb.velocity_y.max(0.0).powi(2)) / (2.0 * g);
                let target_g = arc_gravity_for_peak(orb.current_peak.max(projected_peak));
                if target_g > *rt.arc_gravity {
                    let blend = 1.0 - (-4.5 * step_dt).exp();
                    *rt.arc_gravity += (target_g - *rt.arc_gravity) * blend;
                }

                orb.boost = orb.boost.max(0.55);
                relax_squash_toward(orb, 0.90, step_dt as f32);
                decay_meteor_intensity(orb, step_dt as f32);
                emit_zone_unlocks(
                    orb.best_altitude,
                    rt.highest_zone_index,
                    &mut events.zone_unlocks,
                );
                collect_crossed_sky_rings(
                    orb,
                    prev_alt,
                    orb.altitude,
                    params,
                    rt.collected_rings,
                    rt.rings_collected_this_arc,
                    &mut events.rings,
                );
                orb.in_updraft = orb.velocity_y > 0.0 && updraft_band_at(orb.altitude).is_some();
                if orb.velocity_y > 0.0 {
                    collect_entered_updrafts(
                        orb,
                        prev_alt,
                        orb.altitude,
                        params,
                        rt.entered_updrafts,
                        &mut events.updrafts,
                    );
                }
                continue;
            }

            // 3. Free parabolic flight under symmetric constant-per-arc gravity + Aurora Updraft buoyancy
            let prev_vy = orb.velocity_y;
            if prev_vy > 0.0 {
                let g_curr = (*rt.arc_gravity).max(GRAVITY);
                let projected_peak = orb.altitude + (prev_vy * prev_vy) / (2.0 * g_curr);
                let target_g = arc_gravity_for_peak(orb.current_peak.max(projected_peak));
                if target_g > *rt.arc_gravity {
                    let blend = 1.0 - (-5.0 * step_dt).exp();
                    *rt.arc_gravity += (target_g - *rt.arc_gravity) * blend;
                }
            } else {
                let min_g = arc_gravity_for_peak(orb.current_peak.max(orb.altitude));
                if *rt.arc_gravity < min_g {
                    *rt.arc_gravity = min_g;
                }
            }

            let g = (*rt.arc_gravity).max(GRAVITY) * params.gravity_multiplier.max(1.0);
            let climbing_in_updraft = prev_vy > 0.0 && updraft_band_at(orb.altitude).is_some();
            let g_eff = if prev_vy <= 0.0 {
                g * DESCENT_GRAVITY_MULTIPLIER
            } else if climbing_in_updraft {
                g * (1.0 - params.updraft_lift_frac.clamp(0.0, 0.85))
            } else {
                g
            };
            let next_alt = orb.altitude + prev_vy * step_dt - 0.5 * g_eff * step_dt * step_dt;
            orb.velocity_y = prev_vy - g_eff * step_dt;
            orb.altitude = next_alt;
            orb.in_updraft = orb.velocity_y > 0.0 && updraft_band_at(orb.altitude).is_some();
            orb.current_peak = orb.current_peak.max(orb.altitude);
            if orb.current_peak > orb.best_altitude {
                orb.best_altitude = orb.current_peak;
                *rt.arc_beat_record = true;
            }
            relax_squash_toward(orb, 1.0, step_dt as f32);

            if orb.velocity_y < -28.0 {
                let target = ((-orb.velocity_y - 28.0) / 105.0).clamp(0.0, 1.0) as f32;
                let blend = 1.0 - (-10.0 * step_dt as f32).exp();
                orb.meteor_intensity += (target - orb.meteor_intensity) * blend;
                *rt.peak_meteor_intensity = (*rt.peak_meteor_intensity).max(orb.meteor_intensity);
            } else {
                decay_meteor_intensity(orb, step_dt as f32);
            }

            if prev_vy > 0.0
                && orb.velocity_y <= 0.0
                && !*rt.peak_emitted_this_arc
                && orb.current_peak >= 1.0
            {
                let is_new_record = *rt.arc_beat_record;
                *rt.arc_beat_record = false;
                *rt.peak_emitted_this_arc = true;
                events.peaks.push(PeakEvent {
                    altitude: orb.current_peak,
                    is_new_record,
                });
            }

            emit_zone_unlocks(
                orb.best_altitude,
                rt.highest_zone_index,
                &mut events.zone_unlocks,
            );
            collect_crossed_sky_rings(
                orb,
                prev_alt,
                orb.altitude.max(0.0),
                params,
                rt.collected_rings,
                rt.rings_collected_this_arc,
                &mut events.rings,
            );
            if prev_vy > 0.0 {
                collect_entered_updrafts(
                    orb,
                    prev_alt,
                    orb.altitude.max(0.0),
                    params,
                    rt.entered_updrafts,
                    &mut events.updrafts,
                );
            }

            // 4. Touchdown at altitude == 0.0 -> balanced payout, ring resonance, capacitor slingshot
            if orb.altitude <= 0.0 && orb.velocity_y < 0.0 {
                let impact_speed = orb.velocity_y.abs();
                orb.altitude = 0.0;
                orb.in_updraft = false;

                let peak = orb.current_peak.max(0.5);
                if peak > orb.best_altitude {
                    orb.best_altitude = peak;
                }
                emit_zone_unlocks(
                    orb.best_altitude,
                    rt.highest_zone_index,
                    &mut events.zone_unlocks,
                );

                // Cliff-paced idle height-to-energy curve (peak^0.90) so each tier settles into a
                // steady farming plateau until you return to the Store for the next breakthrough.
                let peak_factor = (peak / 3.5).max(0.35).powf(0.90);
                let zone_mult = sky_zone_for_altitude(orb.best_altitude).multiplier;
                let meteor_bonus = (1.2 + 1.0 * params.meteor_mastery_level as f64)
                    * (*rt.peak_meteor_intensity as f64)
                    * params.core_meteor_bonus_mult;
                let mut meteor_multiplier = 1.0 + meteor_bonus;
                let draco_triggered = params.draco_meteor_nova && meteor_multiplier >= 1.5;
                if draco_triggered {
                    meteor_multiplier *= 1.35;
                }
                let ring_resonance_mult =
                    1.0 + (*rt.rings_collected_this_arc as f64) * params.ring_resonance_per_ring;
                let orion_chain_mult = if params.orion_prism_chain {
                    1.0 + ((*rt.rings_collected_this_arc / 4) as f64) * 0.25
                } else {
                    1.0
                };

                let landing_energy = params.impact_base_value
                    * peak_factor
                    * params.trampoline_multiplier
                    * zone_mult
                    * meteor_multiplier
                    * ring_resonance_mult
                    * orion_chain_mult
                    * params.combo_multiplier
                    * params.landing_energy_multiplier
                    * params.global_energy_multiplier
                    * params.prestige_energy_multiplier
                    * params.milestone_energy_multiplier;

                orb.charge = orb.max_charge as f64;
                orb.current_peak = 0.0;
                *rt.peak_emitted_this_arc = false;
                *rt.arc_beat_record = false;
                *rt.stage_two_fired_this_arc = false;
                *rt.stage_three_fired_this_arc = false;
                rt.collected_rings.fill(false);
                *rt.rings_collected_this_arc = 0;
                rt.entered_updrafts.fill(false);
                orb.flash = 1.0;
                orb.rocket_burn_remaining = 0.0;
                orb.stage_two_active = false;
                orb.stage_three_active = false;
                orb.meteor_intensity = 0.0;

                let mut capacitor_boost_pct = 0_u32;
                let used_trampoline = params.trampoline_level >= 1;
                if used_trampoline {
                    let retained_height = peak * params.trampoline_retention;
                    if retained_height >= MIN_REBOUND_HEIGHT_M {
                        let streak_add = if draco_triggered { 2 } else { 1 };
                        *rt.bounce_streak = rt.bounce_streak.saturating_add(streak_add);
                        *rt.best_streak = (*rt.best_streak).max(*rt.bounce_streak);

                        // Kinetic Capacitor converts downward Meteor Slam intensity into slingshot velocity!
                        let cap_frac =
                            params.kinetic_capacitor_boost * (*rt.peak_meteor_intensity as f64);
                        capacitor_boost_pct = (cap_frac * 100.0).round() as u32;
                        let base_launch_vy = launch_speed_for_peak_altitude(retained_height);
                        let launch_vy = base_launch_vy * (1.0 + cap_frac);
                        let launch_g = if cap_frac > 1e-4 {
                            arc_gravity_for_peak(peak_altitude_for_launch_speed(launch_vy))
                        } else {
                            arc_gravity_for_peak(retained_height)
                        };
                        // Speed-scaled elastic trampoline depth & dwell: faster hits stretch much
                        // deeper and hold slightly longer before catapulting upward with a spring twang.
                        let speed_norm = (impact_speed / 28.0).max(0.0).ln_1p();
                        let dip_amp = (0.38 + 0.50 * speed_norm as f32).clamp(0.38, 1.65);
                        let stretch_t = ((dip_amp - 0.38) / (1.65 - 0.38)).clamp(0.0, 1.0);
                        let contact_duration = TRAMPOLINE_CONTACT_DURATION
                            + stretch_t
                                * (TRAMPOLINE_MAX_CONTACT_DURATION - TRAMPOLINE_CONTACT_DURATION);
                        *rt.contact = TrampolineContactState {
                            elapsed: 0.0,
                            duration: contact_duration,
                            dip_amp,
                            launch_vy,
                            launch_gravity: launch_g,
                            ignite_rocket: params.booster_rocket_level >= 1
                                && params.rocket_burn_duration > 0.0,
                            rocket_burn_duration: params.rocket_burn_duration,
                        };
                        orb.velocity_y = 0.0;
                        orb.trampoline_contact = 0.0;
                        *rt.trampoline_flex = 0.0;
                        *rt.trampoline_flex_vel = 0.0;
                    } else {
                        orb.velocity_y = 0.0;
                        orb.trampoline_contact = 0.0;
                        *rt.arc_gravity = GRAVITY;
                        *rt.bounce_streak = 0;
                        *rt.trampoline_flex_vel = 7.0;
                    }
                } else {
                    // Subtle natural rubbery bounce on the base floor (capped at 4.5m so it feels
                    // tactile and alive without competing with the Vapor Trampoline upgrade).
                    let natural_height = (peak * FLOOR_NATURAL_BOUNCE_RETENTION)
                        .min(FLOOR_NATURAL_BOUNCE_MAX_HEIGHT_M);
                    orb.trampoline_contact = 0.0;
                    *rt.bounce_streak = 0;
                    if natural_height >= MIN_REBOUND_HEIGHT_M {
                        orb.velocity_y = launch_speed_for_peak_altitude(natural_height);
                        *rt.arc_gravity = arc_gravity_for_peak(natural_height);
                        orb.squash_x = 1.18;
                    } else {
                        orb.velocity_y = 0.0;
                        *rt.arc_gravity = GRAVITY;
                    }
                }

                *rt.peak_meteor_intensity = 0.0;

                events.landings.push(LandingEvent {
                    peak_altitude: peak,
                    energy_gained: landing_energy,
                    used_trampoline,
                    impact_speed,
                    meteor_multiplier,
                    capacitor_boost_pct,
                });
            }
        }
    }

    if !rt.contact.is_active() {
        step_trampoline_spring(dt, rt.trampoline_flex, rt.trampoline_flex_vel);
    }

    events
}

fn collect_crossed_sky_rings(
    orb: &mut OrbState,
    prev_alt: f64,
    curr_alt: f64,
    params: SkyClimbParams,
    collected_rings: &mut [bool; SKY_RING_ALTITUDES.len()],
    rings_collected_this_arc: &mut u32,
    out_rings: &mut Vec<RingCollectEvent>,
) {
    let lo = prev_alt.min(curr_alt);
    let hi = prev_alt.max(curr_alt);
    if hi <= lo {
        return;
    }

    let zone_mult = sky_zone_for_altitude(orb.best_altitude).multiplier;
    for (idx, &ring_alt) in SKY_RING_ALTITUDES.iter().enumerate() {
        if collected_rings[idx] {
            continue;
        }
        if ring_alt >= lo && ring_alt <= hi {
            collected_rings[idx] = true;
            *rings_collected_this_arc = rings_collected_this_arc.saturating_add(1);

            let is_prism = is_prism_ring_index(
                idx,
                params
                    .ring_resonance_level
                    .max(u32::from(params.prism_rings_enabled)),
            );
            let charge_grant = if is_prism { 2.0 } else { 1.0 };
            let max_c = orb.max_charge as f64;
            let charge_refilled = orb.charge < max_c - 1e-6;
            orb.charge = (orb.charge + charge_grant).min(max_c);

            let prism_mult = if is_prism { 3.0 } else { 1.0 };
            let alt_factor = (ring_alt / 3.0).max(1.0).powf(0.92);
            let energy = params.impact_base_value
                * alt_factor
                * 0.35
                * prism_mult
                * params.ring_energy_multiplier
                * params.global_energy_multiplier
                * zone_mult
                * params.combo_multiplier
                * params.prestige_energy_multiplier
                * params.milestone_energy_multiplier;

            out_rings.push(RingCollectEvent {
                ring_index: idx,
                altitude: ring_alt,
                energy_gained: energy,
                charge_refilled,
                is_prism,
            });
        }
    }
}

fn collect_entered_updrafts(
    orb: &OrbState,
    prev_alt: f64,
    curr_alt: f64,
    params: SkyClimbParams,
    entered_updrafts: &mut [bool; AURORA_UPDRAFT_BANDS.len()],
    out_updrafts: &mut Vec<UpdraftEvent>,
) {
    let lo = prev_alt.min(curr_alt);
    let hi = prev_alt.max(curr_alt);
    if hi <= lo {
        return;
    }
    let zone_mult = sky_zone_for_altitude(orb.best_altitude).multiplier;
    for (idx, &(min_alt, max_alt)) in AURORA_UPDRAFT_BANDS.iter().enumerate() {
        if entered_updrafts[idx] {
            continue;
        }
        if hi >= min_alt && lo <= max_alt {
            entered_updrafts[idx] = true;
            let mid_alt = 0.5 * (min_alt + max_alt);
            let alt_factor = (mid_alt / 4.0).max(1.0).powf(0.88);
            let energy = params.impact_base_value
                * alt_factor
                * 0.45
                * params.updraft_energy_mult
                * zone_mult
                * params.combo_multiplier
                * params.global_energy_multiplier
                * params.prestige_energy_multiplier
                * params.milestone_energy_multiplier;
            out_updrafts.push(UpdraftEvent {
                band_index: idx,
                altitude: curr_alt.clamp(min_alt, max_alt),
                energy_gained: energy,
            });
        }
    }
}

fn relax_squash_toward(orb: &mut OrbState, target: f32, dt: f32) {
    let blend = 1.0 - (-14.0 * dt).exp();
    orb.squash_x += (target - orb.squash_x) * blend;
    if (orb.squash_x - target).abs() < 1e-4 {
        orb.squash_x = target;
    }
}

fn decay_meteor_intensity(orb: &mut OrbState, dt: f32) {
    orb.meteor_intensity *= (-10.0 * dt).exp();
    if orb.meteor_intensity < 0.005 {
        orb.meteor_intensity = 0.0;
    }
}

fn emit_zone_unlocks(
    altitude: f64,
    highest_zone_index: &mut usize,
    zone_unlocks: &mut Vec<ZoneUnlockEvent>,
) {
    while let Some(next_zone) = next_sky_zone(*highest_zone_index) {
        if altitude >= next_zone.min_altitude {
            *highest_zone_index = next_zone.index;
            zone_unlocks.push(ZoneUnlockEvent {
                zone_index: next_zone.index,
                zone_name: next_zone.name,
                multiplier: next_zone.multiplier,
            });
        } else {
            break;
        }
    }
}

fn step_trampoline_spring(dt: f32, flex: &mut f32, flex_vel: &mut f32) {
    let substeps = (dt / MAX_SPRING_SUBSTEP).ceil().max(1.0) as u32;
    let sub_dt = dt / (substeps as f32);

    for _ in 0..substeps {
        let acc = -SPRING_STIFFNESS * *flex - SPRING_DAMPING * *flex_vel;
        *flex_vel += acc * sub_dt;
        *flex += *flex_vel * sub_dt;
    }

    if !flex.is_finite() || !flex_vel.is_finite() || (flex.abs() < 1e-4 && flex_vel.abs() < 1e-3) {
        *flex = 0.0;
        *flex_vel = 0.0;
    }
}
