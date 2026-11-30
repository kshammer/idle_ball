//! Unlimited-sky vertical gravity-bounce physics (real meters), coupled elastic trampoline
//! repeat-bounce, smooth-throttle automatic booster rocket burns, meteor re-entry slam, and sky zone unlocks.

use serde::{Deserialize, Serialize};

use crate::economy::{BASE_MAX_CHARGE, next_sky_zone, sky_zone_for_altitude};

/// Base downward gravitational acceleration in meters per second squared.
pub const GRAVITY: f64 = 30.0;
/// Reference peak altitude (meters) where gentle air-time compression begins scaling `arc_gravity`.
pub const GRAVITY_SCALE_REF_ALTITUDE: f64 = 180.0;
/// Sub-linear exponent (`0.62`) so higher arcs hang noticeably longer while extreme km+ arcs stay brisk.
pub const GRAVITY_SCALE_EXPONENT: f64 = 0.62;
/// Duration (seconds) of the coupled harmonic trampoline compression-and-launch contact (~4 frames at 60fps).
pub const TRAMPOLINE_CONTACT_DURATION: f32 = 0.068;

/// Returns symmetric constant-per-arc downward gravitational acceleration (`m/s^2`) for a bounce
/// reaching `peak_altitude` meters.
///
/// Using the same constant gravity for rise and fall gives every bounce a clean parabolic arc
/// (smooth float at apex, continuous acceleration all the way down) and ensures trampoline
/// rebounds retain realistic elastic speed (`~82%..99%` of impact speed).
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

    // Initial guess blending low-altitude linear and high-altitude asymptotic limits.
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
const SPRING_STIFFNESS: f32 = 340.0;
const SPRING_DAMPING: f32 = 12.0;
const MAX_SPRING_SUBSTEP: f32 = 0.005;
const MIN_REBOUND_HEIGHT_M: f64 = 0.45;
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
    pub meteor_intensity: f32,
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
            meteor_intensity: 0.0,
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

/// Emitted when the orb lands back on the floor or trampoline (`altitude == 0.0`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LandingEvent {
    pub peak_altitude: f64,
    pub energy_gained: f64,
    pub used_trampoline: bool,
    pub impact_speed: f64,
    pub meteor_multiplier: f64,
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
    pub charge_remaining: f64,
    pub succeeded: bool,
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
    pub zone_unlocks: Vec<ZoneUnlockEvent>,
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
    pub prestige_energy_multiplier: f64,
    pub meteor_mastery_level: u32,
}

/// Immediately releases an active coupled trampoline contact into upward flight.
pub(crate) fn release_trampoline_contact(
    orb: &mut OrbState,
    contact: &mut TrampolineContactState,
    arc_gravity: &mut f64,
    trampoline_flex: &mut f32,
    trampoline_flex_vel: &mut f32,
) {
    if !contact.is_active() {
        return;
    }
    let released = *contact;
    *contact = TrampolineContactState::default();

    orb.trampoline_contact = 0.0;
    orb.altitude = 0.0;
    orb.velocity_y = released.launch_vy;
    *arc_gravity = released.launch_gravity.max(GRAVITY);
    orb.squash_x = 0.68;

    // Hand off smooth upward recoil velocity to the free damped trampoline spring.
    *trampoline_flex = 0.0;
    *trampoline_flex_vel = -released.dip_amp * 14.0;

    if released.ignite_rocket && released.rocket_burn_duration > 0.0 {
        orb.rocket_burn_remaining = released.rocket_burn_duration;
        orb.rocket_burn_duration = released.rocket_burn_duration;
    }
}

/// Integrates symmetric parabolic gravity, smooth-throttle rocket burn, meteor re-entry,
/// apex/landing detection, and coupled elastic trampoline rebound.
#[allow(clippy::too_many_arguments)]
pub(crate) fn step_sky_climb(
    orb: &mut OrbState,
    dt: f32,
    params: SkyClimbParams,
    arc_gravity: &mut f64,
    contact: &mut TrampolineContactState,
    peak_emitted_this_arc: &mut bool,
    arc_beat_record: &mut bool,
    trampoline_flex: &mut f32,
    trampoline_flex_vel: &mut f32,
    peak_meteor_intensity: &mut f32,
    highest_zone_index: &mut usize,
) -> (Vec<LandingEvent>, Vec<PeakEvent>, Vec<ZoneUnlockEvent>) {
    let boost_decay = (-2.2 * dt).exp();
    orb.boost *= boost_decay;
    if orb.boost < 0.005 {
        orb.boost = 0.0;
    }
    orb.flash = (orb.flash - 3.5 * dt).max(0.0);

    let mut landings = Vec::new();
    let mut peaks = Vec::new();
    let mut zone_unlocks = Vec::new();

    let is_resting = !contact.is_active()
        && orb.altitude <= 0.0
        && orb.velocity_y <= 0.0
        && orb.rocket_burn_remaining <= 0.0;

    if is_resting {
        orb.altitude = 0.0;
        orb.velocity_y = 0.0;
        orb.trampoline_contact = 0.0;
        orb.meteor_intensity = 0.0;
        *arc_gravity = GRAVITY;
        relax_squash_toward(orb, 1.0, dt);
    } else {
        let substeps = ((dt as f64) / MAX_GRAVITY_SUBSTEP).ceil().max(1.0) as u32;
        let sub_dt = (dt as f64) / (substeps as f64);

        for _ in 0..substeps {
            let mut step_dt = sub_dt;

            // 1. Coupled elastic trampoline compression-and-launch contact (~68ms harmonic half-sine)
            if contact.is_active() {
                contact.elapsed += step_dt as f32;
                if contact.elapsed < contact.duration {
                    let frac = (contact.elapsed / contact.duration).clamp(0.0, 1.0);
                    let flex = contact.dip_amp * (frac * std::f32::consts::PI).sin();
                    orb.altitude = 0.0;
                    orb.velocity_y = 0.0;
                    orb.trampoline_contact = flex;
                    orb.squash_x = 1.0 + 0.30 * flex;
                    *trampoline_flex = flex;
                    *trampoline_flex_vel = 0.0;
                    decay_meteor_intensity(orb, step_dt as f32);
                    continue;
                } else {
                    let leftover = (contact.elapsed - contact.duration).max(0.0) as f64;
                    release_trampoline_contact(
                        orb,
                        contact,
                        arc_gravity,
                        trampoline_flex,
                        trampoline_flex_vel,
                    );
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
                *arc_gravity = GRAVITY;
                relax_squash_toward(orb, 1.0, step_dt as f32);
                break;
            }

            orb.trampoline_contact = 0.0;

            // 2. Smooth-throttle Booster Rocket burn (continuously blends thrust against arc gravity)
            if orb.rocket_burn_remaining > 0.0 {
                let rem = orb.rocket_burn_remaining;
                orb.rocket_burn_remaining = (rem - step_dt as f32).max(0.0);

                let throttle = if rem < ROCKET_THROTTLE_TAIL {
                    let t = (rem / ROCKET_THROTTLE_TAIL).clamp(0.0, 1.0) as f64;
                    t * t * (3.0 - 2.0 * t)
                } else {
                    1.0
                };
                let g = (*arc_gravity).max(GRAVITY);
                let net_accel = throttle * (g + params.rocket_accel) - g;

                let prev_vy = orb.velocity_y;
                orb.altitude =
                    (orb.altitude + prev_vy * step_dt + 0.5 * net_accel * step_dt * step_dt)
                        .max(0.0);
                orb.velocity_y = prev_vy + net_accel * step_dt;
                orb.current_peak = orb.current_peak.max(orb.altitude);
                if orb.current_peak > orb.best_altitude {
                    orb.best_altitude = orb.current_peak;
                    *arc_beat_record = true;
                }

                // Smoothly keep arc_gravity calibrated to the climbing arc's projected peak.
                let projected_peak = orb.altitude + (orb.velocity_y.max(0.0).powi(2)) / (2.0 * g);
                let target_g = arc_gravity_for_peak(orb.current_peak.max(projected_peak));
                if target_g > *arc_gravity {
                    let blend = 1.0 - (-4.5 * step_dt).exp();
                    *arc_gravity += (target_g - *arc_gravity) * blend;
                }

                orb.boost = orb.boost.max(0.55);
                relax_squash_toward(orb, 0.90, step_dt as f32);
                decay_meteor_intensity(orb, step_dt as f32);
                emit_zone_unlocks(orb.best_altitude, highest_zone_index, &mut zone_unlocks);
                continue;
            }

            // 3. Free parabolic flight under symmetric constant-per-arc gravity
            let prev_vy = orb.velocity_y;
            if prev_vy > 0.0 {
                let g_curr = (*arc_gravity).max(GRAVITY);
                let projected_peak = orb.altitude + (prev_vy * prev_vy) / (2.0 * g_curr);
                let target_g = arc_gravity_for_peak(orb.current_peak.max(projected_peak));
                if target_g > *arc_gravity {
                    let blend = 1.0 - (-5.0 * step_dt).exp();
                    *arc_gravity += (target_g - *arc_gravity) * blend;
                }
            } else {
                // Ensure manually seeded high-altitude drops use matched arc gravity, then lock constant.
                let min_g = arc_gravity_for_peak(orb.current_peak.max(orb.altitude));
                if *arc_gravity < min_g {
                    *arc_gravity = min_g;
                }
            }

            let g = (*arc_gravity).max(GRAVITY);
            let next_alt = orb.altitude + prev_vy * step_dt - 0.5 * g * step_dt * step_dt;
            orb.velocity_y = prev_vy - g * step_dt;
            orb.altitude = next_alt;
            orb.current_peak = orb.current_peak.max(orb.altitude);
            if orb.current_peak > orb.best_altitude {
                orb.best_altitude = orb.current_peak;
                *arc_beat_record = true;
            }
            relax_squash_toward(orb, 1.0, step_dt as f32);

            if orb.velocity_y < -22.0 {
                let target = ((-orb.velocity_y - 22.0) / 75.0).clamp(0.0, 1.0) as f32;
                let blend = 1.0 - (-10.0 * step_dt as f32).exp();
                orb.meteor_intensity += (target - orb.meteor_intensity) * blend;
                *peak_meteor_intensity = (*peak_meteor_intensity).max(orb.meteor_intensity);
            } else {
                decay_meteor_intensity(orb, step_dt as f32);
            }

            if prev_vy > 0.0
                && orb.velocity_y <= 0.0
                && !*peak_emitted_this_arc
                && orb.current_peak >= 1.0
            {
                let is_new_record = *arc_beat_record;
                *arc_beat_record = false;
                *peak_emitted_this_arc = true;
                peaks.push(PeakEvent {
                    altitude: orb.current_peak,
                    is_new_record,
                });
            }

            emit_zone_unlocks(orb.best_altitude, highest_zone_index, &mut zone_unlocks);

            // 4. Touchdown at altitude == 0.0 -> payout, charge refill, and coupled elastic trampoline contact
            if orb.altitude <= 0.0 && orb.velocity_y < 0.0 {
                let impact_speed = orb.velocity_y.abs();
                orb.altitude = 0.0;

                let peak = orb.current_peak.max(0.5);
                if peak > orb.best_altitude {
                    orb.best_altitude = peak;
                }
                emit_zone_unlocks(orb.best_altitude, highest_zone_index, &mut zone_unlocks);

                let peak_factor = (peak / 2.5).max(0.4).powf(1.32);
                let zone_mult = sky_zone_for_altitude(orb.best_altitude).multiplier;
                let meteor_multiplier = 1.0
                    + (1.5 + 1.5 * params.meteor_mastery_level as f64)
                        * (*peak_meteor_intensity as f64);
                let landing_energy = params.impact_base_value
                    * peak_factor
                    * params.trampoline_multiplier
                    * zone_mult
                    * meteor_multiplier
                    * params.prestige_energy_multiplier;

                orb.charge = orb.max_charge as f64;
                orb.current_peak = 0.0;
                *peak_emitted_this_arc = false;
                *arc_beat_record = false;
                orb.flash = 1.0;
                orb.rocket_burn_remaining = 0.0;
                orb.meteor_intensity = 0.0;

                let used_trampoline = params.trampoline_level >= 1;
                if used_trampoline {
                    let retained_height = peak * params.trampoline_retention;
                    if retained_height >= MIN_REBOUND_HEIGHT_M {
                        let launch_g = arc_gravity_for_peak(retained_height);
                        let launch_vy = launch_speed_for_peak_altitude(retained_height);
                        let dip_amp = ((impact_speed / 42.0).powf(0.50) as f32).clamp(0.36, 1.12);
                        *contact = TrampolineContactState {
                            elapsed: 0.0,
                            duration: TRAMPOLINE_CONTACT_DURATION,
                            dip_amp,
                            launch_vy,
                            launch_gravity: launch_g,
                            ignite_rocket: params.booster_rocket_level >= 1
                                && params.rocket_burn_duration > 0.0,
                            rocket_burn_duration: params.rocket_burn_duration,
                        };
                        orb.velocity_y = 0.0;
                        orb.trampoline_contact = 0.0;
                        *trampoline_flex = 0.0;
                        *trampoline_flex_vel = 0.0;
                    } else {
                        orb.velocity_y = 0.0;
                        orb.trampoline_contact = 0.0;
                        *arc_gravity = GRAVITY;
                        *trampoline_flex_vel = 7.0;
                    }
                } else {
                    orb.velocity_y = 0.0;
                    orb.trampoline_contact = 0.0;
                    *arc_gravity = GRAVITY;
                }

                *peak_meteor_intensity = 0.0;

                landings.push(LandingEvent {
                    peak_altitude: peak,
                    energy_gained: landing_energy,
                    used_trampoline,
                    impact_speed,
                    meteor_multiplier,
                });
            }
        }
    }

    if !contact.is_active() {
        step_trampoline_spring(dt, trampoline_flex, trampoline_flex_vel);
    }

    (landings, peaks, zone_unlocks)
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
