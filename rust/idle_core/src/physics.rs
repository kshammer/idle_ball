//! Unlimited-sky vertical gravity-bounce physics (real meters), elastic trampoline catch/catapult,
//! automatic booster rocket burns, meteor re-entry slam, and sky zone unlocks.

use std::f32::consts::PI;

use serde::{Deserialize, Serialize};

use crate::economy::{BASE_MAX_CHARGE, next_sky_zone, sky_zone_for_altitude};

/// Base downward gravitational acceleration in meters per second squared.
pub const GRAVITY: f64 = 28.0;
/// Altitude multiplier applied to downward gravity while rising (`GRAVITY * (1 + scale * altitude)`).
/// Keeps high-altitude climbs snappy and bounded (~1.9s asymptotic max rise time) instead of
/// crawling upward for minutes at kilometer+ altitudes.
pub const RISE_GRAVITY_ALTITUDE_SCALE: f64 = 0.024;
/// Altitude multiplier applied to downward gravity while falling (`GRAVITY * (1 + scale * altitude)`).
/// Stronger than `RISE_GRAVITY_ALTITUDE_SCALE` so descents always feel faster and punchier (~1.27s max).
pub const FALL_GRAVITY_ALTITUDE_SCALE: f64 = 0.055;

/// Returns effective downward gravitational acceleration (`m/s^2`).
///
/// Both rising and falling gravity scale smoothly with altitude so bounces remain snappy
/// and bounded at every scale (meters to millions of kilometers), while falling gravity
/// pulls harder than rising gravity for punchy high-altitude drops.
pub fn effective_gravity(altitude: f64, velocity_y: f64) -> f64 {
    if altitude <= 0.0 {
        return GRAVITY;
    }
    let scale = if velocity_y <= 0.0 {
        FALL_GRAVITY_ALTITUDE_SCALE
    } else {
        RISE_GRAVITY_ALTITUDE_SCALE
    };
    GRAVITY * (1.0 + scale * altitude)
}

/// Exact peak altitude (meters) reached from ground launch speed `v` under rising gravity.
pub fn peak_altitude_for_launch_speed(launch_speed: f64) -> f64 {
    if !launch_speed.is_finite() || launch_speed <= 0.0 {
        return 0.0;
    }
    let k = RISE_GRAVITY_ALTITUDE_SCALE;
    let linear_h = (launch_speed * launch_speed) / (2.0 * GRAVITY);
    ((1.0 + 2.0 * k * linear_h).sqrt() - 1.0) / k
}

/// Exact ground launch speed (`m/s`) required to reach `peak_altitude` under rising gravity.
pub fn launch_speed_for_peak_altitude(peak_altitude: f64) -> f64 {
    if !peak_altitude.is_finite() || peak_altitude <= 0.0 {
        return 0.0;
    }
    let k = RISE_GRAVITY_ALTITUDE_SCALE;
    (2.0 * GRAVITY * (peak_altitude + 0.5 * k * peak_altitude * peak_altitude)).sqrt()
}

const MAX_GRAVITY_SUBSTEP: f64 = 1.0 / 120.0;
const SPRING_STIFFNESS: f32 = 230.0;
const SPRING_DAMPING: f32 = 7.0;
const MAX_SPRING_SUBSTEP: f32 = 0.005;
const CATCH_DURATION_SECS: f32 = 0.135;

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

/// Internal state for the elastic trampoline catch-and-catapult phase.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct TrampolineCatchState {
    pub active: bool,
    pub timer: f32,
    pub duration: f32,
    pub depth: f32,
    pub pending_launch_speed: f64,
}

/// Frame parameters for the vertical sky-climb physics step.
#[derive(Debug, Clone, Copy)]
pub(crate) struct SkyClimbParams {
    pub trampoline_level: u32,
    pub trampoline_base_launch_speed: f64,
    pub trampoline_retention: f64,
    pub trampoline_multiplier: f64,
    pub impact_base_value: f64,
    pub booster_rocket_level: u32,
    pub rocket_accel: f64,
    pub rocket_burn_duration: f32,
    pub prestige_energy_multiplier: f64,
    pub meteor_mastery_level: u32,
}

/// Completes the trampoline catch phase and snaps the orb skyward (also igniting Booster Rocket if owned).
pub(crate) fn complete_catapult(
    orb: &mut OrbState,
    catch: &mut TrampolineCatchState,
    trampoline_flex: &mut f32,
    trampoline_flex_vel: &mut f32,
    booster_rocket_level: u32,
    rocket_burn_duration: f32,
) {
    catch.active = false;
    catch.timer = 0.0;
    orb.trampoline_contact = 0.0;
    orb.velocity_y = catch.pending_launch_speed;
    orb.squash_x = 0.68;
    *trampoline_flex = 0.0;
    *trampoline_flex_vel = -15.5;
    if booster_rocket_level >= 1 && rocket_burn_duration > 0.0 {
        orb.rocket_burn_remaining = rocket_burn_duration;
        orb.rocket_burn_duration = rocket_burn_duration;
    }
}

/// Integrates gravity, rocket burn, meteor re-entry, apex/landing detection, and trampoline catch/spring.
#[allow(clippy::too_many_arguments)]
pub(crate) fn step_sky_climb(
    orb: &mut OrbState,
    dt: f32,
    params: SkyClimbParams,
    peak_emitted_this_arc: &mut bool,
    arc_beat_record: &mut bool,
    trampoline_flex: &mut f32,
    trampoline_flex_vel: &mut f32,
    catch: &mut TrampolineCatchState,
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

    if !catch.active
        && orb.altitude <= 0.0
        && orb.velocity_y <= 0.0
        && params.trampoline_level == 0
        && orb.rocket_burn_remaining <= 0.0
    {
        orb.altitude = 0.0;
        orb.velocity_y = 0.0;
        orb.meteor_intensity = 0.0;
        relax_squash_toward(orb, 1.0, dt);
    } else {
        let substeps = ((dt as f64) / MAX_GRAVITY_SUBSTEP).ceil().max(1.0) as u32;
        let sub_dt = (dt as f64) / (substeps as f64);

        for _ in 0..substeps {
            if catch.active {
                catch.timer += sub_dt as f32;
                if catch.timer >= catch.duration {
                    complete_catapult(
                        orb,
                        catch,
                        trampoline_flex,
                        trampoline_flex_vel,
                        params.booster_rocket_level,
                        params.rocket_burn_duration,
                    );
                } else {
                    let phase = (catch.timer / catch.duration).clamp(0.0, 1.0);
                    let comp = (phase * PI).sin();
                    *trampoline_flex = comp * catch.depth;
                    orb.trampoline_contact = *trampoline_flex;
                    orb.squash_x = 1.0 + 0.44 * comp;
                }
                continue;
            }

            if orb.altitude <= 0.0
                && orb.velocity_y <= 0.0
                && params.trampoline_level == 0
                && orb.rocket_burn_remaining <= 0.0
            {
                orb.altitude = 0.0;
                orb.velocity_y = 0.0;
                orb.meteor_intensity = 0.0;
                relax_squash_toward(orb, 1.0, sub_dt as f32);
                break;
            }

            if orb.rocket_burn_remaining > 0.0 {
                orb.rocket_burn_remaining = (orb.rocket_burn_remaining - sub_dt as f32).max(0.0);
                let prev_vy = orb.velocity_y;
                orb.velocity_y += params.rocket_accel * sub_dt;
                orb.altitude =
                    (orb.altitude + prev_vy * sub_dt + 0.5 * params.rocket_accel * sub_dt * sub_dt)
                        .max(0.0);
                orb.current_peak = orb.current_peak.max(orb.altitude);
                if orb.current_peak > orb.best_altitude {
                    orb.best_altitude = orb.current_peak;
                    *arc_beat_record = true;
                }
                orb.boost = orb.boost.max(0.55);
                relax_squash_toward(orb, 0.90, sub_dt as f32);
                decay_meteor_intensity(orb, sub_dt as f32);
                emit_zone_unlocks(orb.best_altitude, highest_zone_index, &mut zone_unlocks);
                continue;
            }

            let prev_vy = orb.velocity_y;
            let g0 = effective_gravity(orb.altitude, prev_vy);
            let next_alt = orb.altitude + prev_vy * sub_dt - 0.5 * g0 * sub_dt * sub_dt;
            let est_vy = prev_vy - g0 * sub_dt;
            let g1 = effective_gravity(next_alt.max(0.0), est_vy);
            orb.velocity_y = prev_vy - 0.5 * (g0 + g1) * sub_dt;
            orb.altitude = next_alt;
            orb.current_peak = orb.current_peak.max(orb.altitude);
            if orb.current_peak > orb.best_altitude {
                orb.best_altitude = orb.current_peak;
                *arc_beat_record = true;
            }
            relax_squash_toward(orb, 1.0, sub_dt as f32);

            if orb.velocity_y < -22.0 {
                let target = ((-orb.velocity_y - 22.0) / 75.0).clamp(0.0, 1.0) as f32;
                let blend = 1.0 - (-10.0 * sub_dt as f32).exp();
                orb.meteor_intensity += (target - orb.meteor_intensity) * blend;
                *peak_meteor_intensity = (*peak_meteor_intensity).max(orb.meteor_intensity);
            } else {
                decay_meteor_intensity(orb, sub_dt as f32);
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
                    let peak_equiv_speed = launch_speed_for_peak_altitude(peak);
                    let catapult_bonus = 1.0 + 0.20 * (*peak_meteor_intensity as f64);
                    let effective_retention = (params.trampoline_retention
                        * (1.0 + 0.08 * (*peak_meteor_intensity as f64)))
                        .min(0.96);
                    let pending_launch_speed = (params.trampoline_base_launch_speed
                        * catapult_bonus)
                        .max(peak_equiv_speed * effective_retention);

                    catch.active = true;
                    catch.duration = CATCH_DURATION_SECS;
                    catch.timer = (sub_dt as f32 * 0.5).min(CATCH_DURATION_SECS * 0.1);
                    catch.depth = (0.88 + 0.55 * *peak_meteor_intensity).clamp(0.88, 1.45);
                    catch.pending_launch_speed = pending_launch_speed;

                    let phase = (catch.timer / catch.duration).clamp(0.0, 1.0);
                    let comp = (phase * PI).sin();
                    *trampoline_flex = comp * catch.depth;
                    *trampoline_flex_vel = 0.0;
                    orb.trampoline_contact = *trampoline_flex;
                    orb.squash_x = 1.0 + 0.44 * comp;
                    orb.velocity_y = 0.0;
                } else {
                    orb.velocity_y = 0.0;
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

    if !catch.active {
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
