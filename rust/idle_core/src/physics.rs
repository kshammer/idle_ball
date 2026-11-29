//! Vertical gravity-bounce physics, elastic trampoline spring, and tap impulses.

use serde::{Deserialize, Serialize};

/// Normalized ball radius inside the `[0.0, 1.0] x [0.0, 1.0]` chamber.
pub const BALL_RADIUS: f32 = 0.032;
/// Normalized Y coordinate of the chamber floor / trampoline surface.
pub const FLOOR_Y: f32 = 0.86;
/// Normalized X coordinate of the left Force Box wall.
pub const BOX_LEFT_X: f32 = 0.12;
/// Normalized X coordinate of the right Force Box wall.
pub const BOX_RIGHT_X: f32 = 0.88;
/// Downward gravitational acceleration in chamber units per second squared.
pub const GRAVITY: f32 = 1.85;
/// Soft upper sky limit when no ceiling is installed.
pub const SKY_Y: f32 = 0.06;
/// Maximum allowed ball glow boost component.
pub const MAX_BALL_BOOST: f32 = 1.5;
/// Normalized tap shockwave visual radius.
pub const TAP_SHOCKWAVE_RADIUS: f32 = 0.22;

const GOLDEN_RATIO_CONJUGATE: f32 = 0.618_034;
const SPRING_STIFFNESS: f32 = 140.0;
const SPRING_DAMPING: f32 = 14.0;
const MAX_SPRING_SUBSTEP: f32 = 0.005;
const FLOOR_REST_EPS: f32 = 1e-4;
const FLOOR_BOUNCE_MIN_IMPACT: f32 = 0.22;
const FLOOR_RESTITUTION: f32 = 0.42;
const FLOOR_SETTLE_SPEED: f32 = 0.18;
const TRAMPOLINE_MAX_REBOUND_SPEED: f32 = 2.85;
const MAX_TAP_RISING_SPEED: f32 = 2.65;
const MAX_BOX_VX: f32 = 1.1;
const MIN_BOX_VX: f32 = 0.18;

/// Cosmic orb hue palette (0.0..1.0 HSV hue).
const COSMIC_HUES: [f32; 6] = [0.53, 0.63, 0.74, 0.84, 0.58, 0.79];

/// Chamber physics mode seam for future layer/mode expansion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChamberMode {
    VerticalBounce,
}

/// Which boundary wall a ball collided with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WallSide {
    Left,
    Right,
    Top,
    Bottom,
}

impl WallSide {
    /// Numeric wall identifier (`Left=0, Right=1, Top=2, Bottom=3`).
    pub fn as_u8(self) -> u8 {
        match self {
            WallSide::Left => 0,
            WallSide::Right => 1,
            WallSide::Top => 2,
            WallSide::Bottom => 3,
        }
    }
}

/// Snapshot of a single bouncing ball in normalized `[0.0, 1.0]` chamber space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BallState {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub radius: f32,
    pub hue: f32,
    pub boost: f32,
    pub flash: f32,
}

/// Emitted when a ball reflects off a chamber wall, floor, or trampoline.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BounceEvent {
    pub ball_id: u32,
    pub x: f32,
    pub y: f32,
    pub wall: WallSide,
    pub energy_gained: f64,
    pub hue: f32,
    pub speed_ratio: f32,
}

/// Emitted when the player taps inside the chamber.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShockwaveEvent {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub energy_gained: f64,
}

/// Result of advancing the simulation by one frame.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StepOutput {
    pub bounces: Vec<BounceEvent>,
}

/// Frame parameters for the vertical-bounce physics step.
#[derive(Debug, Clone, Copy)]
pub(crate) struct VerticalStepParams {
    pub trampoline_level: u32,
    pub trampoline_launch_speed: f32,
    pub trampoline_multiplier: f64,
    pub base_bounce_value: f64,
    pub ceiling_y: Option<f32>,
    pub has_side_walls: bool,
    pub enclosure_multiplier: f64,
}

/// Creates the initial ball resting cleanly on the floor at `(0.5, FLOOR_Y - BALL_RADIUS)`.
pub(crate) fn spawn_initial_ball() -> BallState {
    BallState {
        id: 0,
        x: 0.5,
        y: FLOOR_Y - BALL_RADIUS,
        vx: 0.0,
        vy: 0.0,
        radius: BALL_RADIUS,
        hue: COSMIC_HUES[0],
        boost: 0.0,
        flash: 0.0,
    }
}

/// Creates a newly purchased ball `idx` (`>= 1`) with deterministic X spread across `[0.22, 0.78]`.
pub(crate) fn spawn_extra_ball(
    idx: u32,
    trampoline_level: u32,
    trampoline_launch_speed: f32,
    has_side_walls: bool,
) -> BallState {
    let t = (0.5 + (idx as f32) * GOLDEN_RATIO_CONJUGATE).fract();
    let x = 0.22 + t * (0.78 - 0.22);
    let y = FLOOR_Y - BALL_RADIUS - 0.08;
    let vy = if trampoline_level >= 1 {
        -trampoline_launch_speed
    } else {
        0.0
    };
    let vx = if has_side_walls {
        initial_box_vx(idx, deterministic_sign(idx))
    } else {
        0.0
    };
    let hue = COSMIC_HUES[(idx as usize) % COSMIC_HUES.len()];

    BallState {
        id: idx,
        x,
        y,
        vx,
        vy,
        radius: BALL_RADIUS,
        hue,
        boost: 0.0,
        flash: 0.0,
    }
}

/// Deterministic horizontal velocity for Force Box side-wall ricochets.
pub(crate) fn initial_box_vx(id: u32, sign: f32) -> f32 {
    sign * (0.28 + 0.04 * ((id % 5) as f32))
}

pub(crate) fn deterministic_sign(id: u32) -> f32 {
    if id.is_multiple_of(2) { 1.0 } else { -1.0 }
}

/// Advances all balls and the trampoline spring for `dt` seconds.
pub(crate) fn step_vertical_bounce(
    balls: &mut [BallState],
    dt: f32,
    params: VerticalStepParams,
    trampoline_flex: &mut f32,
    trampoline_flex_vel: &mut f32,
    trampoline_hit_x: &mut f32,
) -> Vec<BounceEvent> {
    if !dt.is_finite() || dt <= 0.0 {
        return Vec::new();
    }
    let dt = dt.clamp(0.0, 0.1);
    let boost_decay = (-2.2 * dt).exp();
    let mut bounces = Vec::new();

    for ball in balls.iter_mut() {
        ball.boost *= boost_decay;
        if ball.boost < 0.005 {
            ball.boost = 0.0;
        }
        ball.flash = (ball.flash - 3.5 * dt).max(0.0);

        let radius = ball.radius;
        let min_x = BOX_LEFT_X + radius;
        let max_x = BOX_RIGHT_X - radius;
        let floor_rest_y = FLOOR_Y - radius;
        let top_limit = params.ceiling_y.unwrap_or(SKY_Y) + radius;

        if !params.has_side_walls {
            ball.vx = 0.0;
            ball.x = ball.x.clamp(min_x, max_x);
        }

        let is_resting_still = params.trampoline_level == 0
            && (ball.y - floor_rest_y).abs() < FLOOR_REST_EPS
            && ball.vy == 0.0
            && ball.vx == 0.0;
        if is_resting_still {
            ball.y = floor_rest_y;
            continue;
        }

        let max_step_dist = (0.45 * radius).max(1e-4);
        let potential_speed = ball.vx.hypot(ball.vy.abs() + GRAVITY * dt);
        let speed_bound = potential_speed.max(if params.trampoline_level >= 1 {
            params
                .trampoline_launch_speed
                .max(TRAMPOLINE_MAX_REBOUND_SPEED)
        } else {
            MAX_TAP_RISING_SPEED
        });
        let steps = ((speed_bound * dt) / max_step_dist).ceil().max(1.0) as u32;
        let sub_dt = dt / (steps as f32);

        for _ in 0..steps {
            let resting = params.trampoline_level == 0
                && (ball.y - floor_rest_y).abs() < FLOOR_REST_EPS
                && ball.vy == 0.0;
            if !resting {
                ball.vy += GRAVITY * sub_dt;
            }

            ball.x += ball.vx * sub_dt;
            ball.y += ball.vy * sub_dt;

            if params.has_side_walls {
                if ball.x <= min_x && ball.vx < 0.0 {
                    ball.x = (2.0 * min_x - ball.x).clamp(min_x, max_x);
                    ball.vx = ball.vx.abs();
                    ball.flash = 1.0;
                    bounces.push(BounceEvent {
                        ball_id: ball.id,
                        x: BOX_LEFT_X,
                        y: ball.y.clamp(top_limit, floor_rest_y),
                        wall: WallSide::Left,
                        energy_gained: params.base_bounce_value * params.enclosure_multiplier,
                        hue: ball.hue,
                        speed_ratio: ball.vx.hypot(ball.vy) / 1.38,
                    });
                } else if ball.x >= max_x && ball.vx > 0.0 {
                    ball.x = (2.0 * max_x - ball.x).clamp(min_x, max_x);
                    ball.vx = -ball.vx.abs();
                    ball.flash = 1.0;
                    bounces.push(BounceEvent {
                        ball_id: ball.id,
                        x: BOX_RIGHT_X,
                        y: ball.y.clamp(top_limit, floor_rest_y),
                        wall: WallSide::Right,
                        energy_gained: params.base_bounce_value * params.enclosure_multiplier,
                        hue: ball.hue,
                        speed_ratio: ball.vx.hypot(ball.vy) / 1.38,
                    });
                }
            } else {
                ball.vx = 0.0;
                ball.x = ball.x.clamp(min_x, max_x);
            }

            if let Some(cy) = params.ceiling_y {
                let min_y = cy + radius;
                if ball.y <= min_y && ball.vy < 0.0 {
                    ball.y = (2.0 * min_y - ball.y).clamp(min_y, floor_rest_y);
                    ball.vy = ball.vy.abs() * 0.98;
                    ball.flash = 1.0;
                    bounces.push(BounceEvent {
                        ball_id: ball.id,
                        x: ball.x.clamp(min_x, max_x),
                        y: cy,
                        wall: WallSide::Top,
                        energy_gained: params.base_bounce_value * params.enclosure_multiplier,
                        hue: ball.hue,
                        speed_ratio: ball.vx.hypot(ball.vy) / 1.38,
                    });
                }
            } else {
                let min_y = SKY_Y + radius;
                if ball.y <= min_y && ball.vy < 0.0 {
                    ball.y = min_y;
                    ball.vy = 0.0;
                }
            }

            if ball.y >= floor_rest_y && ball.vy > 0.0 {
                ball.y = floor_rest_y;
                let imp = ball.vy.abs();
                if params.trampoline_level == 0 {
                    if imp >= FLOOR_BOUNCE_MIN_IMPACT {
                        bounces.push(BounceEvent {
                            ball_id: ball.id,
                            x: ball.x.clamp(min_x, max_x),
                            y: FLOOR_Y,
                            wall: WallSide::Bottom,
                            energy_gained: params.base_bounce_value,
                            hue: ball.hue,
                            speed_ratio: imp / 1.38,
                        });
                        ball.flash = 1.0;
                    }
                    let rebound = imp * FLOOR_RESTITUTION;
                    ball.vy = if rebound < FLOOR_SETTLE_SPEED {
                        0.0
                    } else {
                        -rebound
                    };
                } else {
                    let flex_impulse = (5.5 + imp * 2.5).min(11.0);
                    *trampoline_flex_vel = (*trampoline_flex_vel + flex_impulse).min(24.0);
                    *trampoline_hit_x = ball.x.clamp(BOX_LEFT_X, BOX_RIGHT_X);
                    ball.vy = -params
                        .trampoline_launch_speed
                        .max(imp * 0.95)
                        .min(TRAMPOLINE_MAX_REBOUND_SPEED);
                    ball.flash = 1.0;
                    bounces.push(BounceEvent {
                        ball_id: ball.id,
                        x: ball.x.clamp(min_x, max_x),
                        y: FLOOR_Y,
                        wall: WallSide::Bottom,
                        energy_gained: params.base_bounce_value * params.trampoline_multiplier,
                        hue: ball.hue,
                        speed_ratio: ball.vy.abs() / 1.38,
                    });
                }
            } else if ball.y > floor_rest_y {
                ball.y = floor_rest_y;
            }

            ball.x = ball.x.clamp(min_x, max_x);
            ball.y = ball.y.clamp(top_limit, floor_rest_y);
        }
    }

    step_trampoline_spring(dt, trampoline_flex, trampoline_flex_vel);

    bounces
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

/// Applies a manual upward tap impulse to all balls and returns clamped `(x, y)`.
pub(crate) fn apply_vertical_tap(
    balls: &mut [BallState],
    x: f32,
    y: f32,
    tap_launch_speed: f32,
    has_side_walls: bool,
) -> (f32, f32) {
    let tap_x = sanitize_unit_coord(x);
    let tap_y = sanitize_unit_coord(y);

    for ball in balls.iter_mut() {
        if ball.vy >= 0.0 {
            ball.vy = -tap_launch_speed;
        } else {
            ball.vy = (ball.vy - 0.50 * tap_launch_speed).max(-MAX_TAP_RISING_SPEED);
        }

        if has_side_walls {
            let dx = ball.x - tap_x;
            let away_sign = if dx.abs() < 1e-4 {
                deterministic_sign(ball.id)
            } else {
                dx.signum()
            };
            let proximity = 1.0 - (dx.abs() / 0.5).clamp(0.0, 1.0);
            let impulse = away_sign * (0.20 + 0.30 * proximity);
            ball.vx = (ball.vx + impulse).clamp(-MAX_BOX_VX, MAX_BOX_VX);
            if ball.vx.abs() < MIN_BOX_VX {
                ball.vx = initial_box_vx(ball.id, away_sign);
            }
        }

        ball.flash = 0.85;
        ball.boost = (ball.boost + 0.45).min(MAX_BALL_BOOST);
    }

    (tap_x, tap_y)
}

fn sanitize_unit_coord(coord: f32) -> f32 {
    if coord.is_finite() {
        coord.clamp(0.0, 1.0)
    } else {
        0.5
    }
}
