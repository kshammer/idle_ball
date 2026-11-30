//! Unlimited-sky vertical gravity-bounce physics (real meters) and elastic trampoline spring.

use serde::{Deserialize, Serialize};

use crate::economy::BASE_MAX_CHARGE;

/// Base downward gravitational acceleration in meters per second squared.
pub const GRAVITY: f64 = 28.0;
/// Altitude multiplier applied to downward gravity while falling (`GRAVITY * (1 + scale * altitude)`).
pub const FALL_GRAVITY_ALTITUDE_SCALE: f64 = 0.045;

/// Returns effective downward gravitational acceleration (`m/s^2`).
///
/// Rising arcs use base `GRAVITY` for crisp climbing; falling arcs scale up with
/// altitude so higher climbs drop faster with snappy, bounded descent times.
pub fn effective_gravity(altitude: f64, velocity_y: f64) -> f64 {
    if velocity_y <= 0.0 && altitude > 0.0 {
        GRAVITY * (1.0 + FALL_GRAVITY_ALTITUDE_SCALE * altitude)
    } else {
        GRAVITY
    }
}

const MAX_GRAVITY_SUBSTEP: f64 = 1.0 / 120.0;
const SPRING_STIFFNESS: f32 = 140.0;
const SPRING_DAMPING: f32 = 14.0;
const MAX_SPRING_SUBSTEP: f32 = 0.005;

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

/// Result of advancing the simulation by one frame.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StepOutput {
    pub landings: Vec<LandingEvent>,
    pub peaks: Vec<PeakEvent>,
    pub auto_pulses: Vec<PulseEvent>,
}

/// Frame parameters for the vertical sky-climb physics step.
#[derive(Debug, Clone, Copy)]
pub(crate) struct SkyClimbParams {
    pub trampoline_level: u32,
    pub trampoline_base_launch_speed: f64,
    pub trampoline_retention: f64,
    pub trampoline_multiplier: f64,
    pub impact_base_value: f64,
}

/// Integrates gravity, apex/landing detection, and trampoline spring for `dt` seconds.
pub(crate) fn step_sky_climb(
    orb: &mut OrbState,
    dt: f32,
    params: SkyClimbParams,
    peak_emitted_this_arc: &mut bool,
    trampoline_flex: &mut f32,
    trampoline_flex_vel: &mut f32,
) -> (Vec<LandingEvent>, Vec<PeakEvent>) {
    let boost_decay = (-2.2 * dt).exp();
    orb.boost *= boost_decay;
    if orb.boost < 0.005 {
        orb.boost = 0.0;
    }
    orb.flash = (orb.flash - 3.5 * dt).max(0.0);

    let mut landings = Vec::new();
    let mut peaks = Vec::new();

    if orb.altitude <= 0.0 && orb.velocity_y <= 0.0 && params.trampoline_level == 0 {
        orb.altitude = 0.0;
        orb.velocity_y = 0.0;
    } else {
        let substeps = ((dt as f64) / MAX_GRAVITY_SUBSTEP).ceil().max(1.0) as u32;
        let sub_dt = (dt as f64) / (substeps as f64);

        for _ in 0..substeps {
            if orb.altitude <= 0.0 && orb.velocity_y <= 0.0 && params.trampoline_level == 0 {
                orb.altitude = 0.0;
                orb.velocity_y = 0.0;
                break;
            }

            let prev_vy = orb.velocity_y;
            let g0 = effective_gravity(orb.altitude, prev_vy);
            let next_alt = orb.altitude + prev_vy * sub_dt - 0.5 * g0 * sub_dt * sub_dt;
            let est_vy = prev_vy - g0 * sub_dt;
            let g1 = effective_gravity(next_alt.max(0.0), est_vy);
            orb.velocity_y = prev_vy - 0.5 * (g0 + g1) * sub_dt;
            orb.altitude = next_alt;
            orb.current_peak = orb.current_peak.max(orb.altitude);

            if prev_vy > 0.0
                && orb.velocity_y <= 0.0
                && !*peak_emitted_this_arc
                && orb.current_peak >= 1.0
            {
                let is_new_record = orb.current_peak > orb.best_altitude;
                if is_new_record {
                    orb.best_altitude = orb.current_peak;
                }
                *peak_emitted_this_arc = true;
                peaks.push(PeakEvent {
                    altitude: orb.current_peak,
                    is_new_record,
                });
            }

            if orb.altitude <= 0.0 && orb.velocity_y < 0.0 {
                let impact_speed = orb.velocity_y.abs();
                orb.altitude = 0.0;

                let peak = orb.current_peak.max(0.5);
                if peak > orb.best_altitude {
                    orb.best_altitude = peak;
                }

                let peak_factor = (peak / 2.5).max(0.4).powf(1.32);
                let landing_energy =
                    params.impact_base_value * peak_factor * params.trampoline_multiplier;

                orb.charge = orb.max_charge as f64;
                orb.current_peak = 0.0;
                *peak_emitted_this_arc = false;
                orb.flash = 1.0;

                let used_trampoline = params.trampoline_level >= 1;
                if used_trampoline {
                    let peak_equiv_speed = (2.0 * GRAVITY * peak).sqrt();
                    orb.velocity_y = params
                        .trampoline_base_launch_speed
                        .max(peak_equiv_speed * params.trampoline_retention);
                    let norm_imp = (impact_speed / 25.0).clamp(0.4, 2.2) as f32;
                    *trampoline_flex_vel += 5.5 + norm_imp * 3.0;
                } else {
                    orb.velocity_y = 0.0;
                }

                landings.push(LandingEvent {
                    peak_altitude: peak,
                    energy_gained: landing_energy,
                    used_trampoline,
                    impact_speed,
                });
            }
        }
    }

    step_trampoline_spring(dt, trampoline_flex, trampoline_flex_vel);

    (landings, peaks)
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
