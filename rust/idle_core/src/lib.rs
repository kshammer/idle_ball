//! Pure-Rust simulation engine for Cosmic Pulse (zero Godot dependencies).

pub mod economy;
pub mod format;
pub mod physics;
pub mod save;

pub use economy::{UpgradeId, UpgradeView};
pub use format::{format_number, format_rate};
pub use physics::{
    BALL_RADIUS, BOX_LEFT_X, BOX_RIGHT_X, BallState, BounceEvent, ChamberMode, FLOOR_Y, GRAVITY,
    ShockwaveEvent, StepOutput, WallSide,
};
pub use save::{SAVE_VERSION, SaveData};

use economy::{MAX_SPAWN_BALL_LEVEL, RollingEps, UpgradeState};
use physics::{
    TAP_SHOCKWAVE_RADIUS, VerticalStepParams, apply_vertical_tap, deterministic_sign,
    initial_box_vx, spawn_extra_ball, spawn_initial_ball, step_vertical_bounce,
};

/// Pure-Rust simulation facade for the Cosmic Pulse vertical gravity-bounce idle game.
#[derive(Debug, Clone)]
pub struct Simulation {
    chamber_mode: ChamberMode,
    energy: f64,
    total_energy: f64,
    total_bounces: u64,
    upgrades: UpgradeState,
    balls: Vec<BallState>,
    eps: RollingEps,
    trampoline_flex: f32,
    trampoline_flex_vel: f32,
    trampoline_hit_x: f32,
}

impl Simulation {
    /// Creates a fresh simulation with one orb resting on the floor and zero currency/upgrades.
    pub fn new() -> Self {
        Self {
            chamber_mode: ChamberMode::VerticalBounce,
            energy: 0.0,
            total_energy: 0.0,
            total_bounces: 0,
            upgrades: UpgradeState::default(),
            balls: vec![spawn_initial_ball()],
            eps: RollingEps::default(),
            trampoline_flex: 0.0,
            trampoline_flex_vel: 0.0,
            trampoline_hit_x: 0.5,
        }
    }

    /// Advances physics, trampoline spring, and rolling energy/sec tracking by `dt` seconds.
    ///
    /// Non-finite or non-positive `dt` is ignored; values above `0.1` are clamped.
    pub fn step(&mut self, dt: f32) -> StepOutput {
        if !dt.is_finite() || dt <= 0.0 {
            return StepOutput::default();
        }
        let dt = dt.clamp(0.0, 0.1);
        self.eps.advance(dt);

        let params = VerticalStepParams {
            trampoline_level: self.upgrades.trampoline,
            trampoline_launch_speed: self.upgrades.trampoline_launch_speed(),
            trampoline_multiplier: self.upgrades.trampoline_multiplier(),
            base_bounce_value: self.upgrades.base_bounce_value(),
            ceiling_y: self.upgrades.ceiling_y(),
            has_side_walls: self.upgrades.has_side_walls(),
            enclosure_multiplier: self.upgrades.enclosure_multiplier(),
        };

        let bounces = match self.chamber_mode {
            ChamberMode::VerticalBounce => step_vertical_bounce(
                &mut self.balls,
                dt,
                params,
                &mut self.trampoline_flex,
                &mut self.trampoline_flex_vel,
                &mut self.trampoline_hit_x,
            ),
        };

        for bounce in &bounces {
            self.energy += bounce.energy_gained;
            self.total_energy += bounce.energy_gained;
            self.total_bounces = self.total_bounces.saturating_add(1);
            self.eps.record(bounce.energy_gained);
        }

        StepOutput { bounces }
    }

    /// Launches all orbs upward and awards tap energy at normalized `(x, y)` coordinates.
    pub fn tap(&mut self, x: f32, y: f32) -> ShockwaveEvent {
        let tap_launch_speed = self.upgrades.tap_launch_speed();
        let has_side_walls = self.upgrades.has_side_walls();
        let energy_gained = self.upgrades.tap_energy();

        let (tap_x, tap_y) =
            apply_vertical_tap(&mut self.balls, x, y, tap_launch_speed, has_side_walls);

        self.energy += energy_gained;
        self.total_energy += energy_gained;
        self.eps.record(energy_gained);

        ShockwaveEvent {
            x: tap_x,
            y: tap_y,
            radius: TAP_SHOCKWAVE_RADIUS,
            energy_gained,
        }
    }

    /// Attempts to purchase one level of `id`, returning `true` on success.
    pub fn buy_upgrade(&mut self, id: UpgradeId) -> bool {
        if !self.upgrades.can_afford(id, self.energy) {
            return false;
        }
        let cost = self.upgrades.cost(id);
        let old_level = self.upgrades.level(id);

        self.energy -= cost;
        self.upgrades.increment(id);

        match id {
            UpgradeId::Trampoline => {
                if old_level == 0 {
                    let launch_speed = self.upgrades.trampoline_launch_speed();
                    let floor_rest_y = FLOOR_Y - BALL_RADIUS;
                    for ball in &mut self.balls {
                        if (ball.y - floor_rest_y).abs() < 1e-3 && ball.vy >= -1e-4 {
                            ball.vy = -launch_speed;
                            ball.flash = 1.0;
                        }
                    }
                    self.trampoline_flex_vel = (self.trampoline_flex_vel + 6.5).min(24.0);
                }
            }
            UpgradeId::Enclosure => {
                if old_level == 1 {
                    for ball in &mut self.balls {
                        if ball.vx.abs() < 0.18 {
                            ball.vx = initial_box_vx(ball.id, deterministic_sign(ball.id));
                        }
                    }
                }
            }
            UpgradeId::SpawnBall => {
                let idx = self.balls.len() as u32;
                self.balls.push(spawn_extra_ball(
                    idx,
                    self.upgrades.trampoline,
                    self.upgrades.trampoline_launch_speed(),
                    self.upgrades.has_side_walls(),
                ));
            }
            UpgradeId::BounceValue | UpgradeId::TapPower => {}
        }

        true
    }

    /// Returns UI snapshots for all Layer-1 upgrades in canonical order.
    pub fn upgrades(&self) -> Vec<UpgradeView> {
        UpgradeId::ALL
            .iter()
            .map(|&id| self.upgrades.view(id, self.energy))
            .collect()
    }

    /// Number of upgrades currently affordable and not maxed.
    pub fn affordable_upgrade_count(&self) -> u32 {
        UpgradeId::ALL
            .iter()
            .filter(|&&id| self.upgrades.can_afford(id, self.energy))
            .count() as u32
    }

    /// Returns the current slice of simulated balls.
    pub fn balls(&self) -> &[BallState] {
        &self.balls
    }

    /// Current spendable energy.
    pub fn energy(&self) -> f64 {
        self.energy
    }

    /// Lifetime energy earned.
    pub fn total_energy(&self) -> f64 {
        self.total_energy
    }

    /// Lifetime wall/floor/trampoline bounces recorded.
    pub fn total_bounces(&self) -> u64 {
        self.total_bounces
    }

    /// Rolling 5-second energy-per-second rate.
    pub fn energy_per_sec(&self) -> f64 {
        self.eps.rate()
    }

    /// Active chamber physics mode.
    pub fn chamber_mode(&self) -> ChamberMode {
        self.chamber_mode
    }

    /// Base energy awarded per bounce.
    pub fn bounce_value(&self) -> f64 {
        self.upgrades.base_bounce_value()
    }

    /// Current Trampoline upgrade level.
    pub fn trampoline_level(&self) -> u32 {
        self.upgrades.trampoline
    }

    /// Signed damped spring displacement of the trampoline (positive = downward flex).
    pub fn trampoline_flex(&self) -> f32 {
        self.trampoline_flex
    }

    /// Normalized X coordinate in `[BOX_LEFT_X, BOX_RIGHT_X]` of the latest trampoline impact.
    pub fn trampoline_hit_x(&self) -> f32 {
        self.trampoline_hit_x
    }

    /// Current Force Box (`Enclosure`) upgrade level.
    pub fn enclosure_level(&self) -> u32 {
        self.upgrades.enclosure
    }

    /// Normalized Y coordinate of the Force Box ceiling, if unlocked.
    pub fn ceiling_y(&self) -> Option<f32> {
        self.upgrades.ceiling_y()
    }

    /// Whether the Force Box left and right side walls are active.
    pub fn has_side_walls(&self) -> bool {
        self.upgrades.has_side_walls()
    }

    /// Normalized floor / trampoline Y coordinate (`FLOOR_Y`).
    pub fn floor_y(&self) -> f32 {
        FLOOR_Y
    }

    /// Normalized left Force Box wall X coordinate (`BOX_LEFT_X`).
    pub fn box_left_x(&self) -> f32 {
        BOX_LEFT_X
    }

    /// Normalized right Force Box wall X coordinate (`BOX_RIGHT_X`).
    pub fn box_right_x(&self) -> f32 {
        BOX_RIGHT_X
    }

    /// Serializes persistent state into versioned JSON.
    pub fn to_save_json(&self) -> Result<String, String> {
        let payload = SaveData {
            version: SAVE_VERSION,
            chamber_mode: self.chamber_mode,
            energy: self.energy,
            total_energy: self.total_energy,
            total_bounces: self.total_bounces,
            trampoline: self.upgrades.trampoline,
            bounce_value: self.upgrades.bounce_value,
            enclosure: self.upgrades.enclosure,
            spawn_ball: self.upgrades.spawn_ball,
            tap_power: self.upgrades.tap_power,
        };
        payload.to_json()
    }

    /// Restores a simulation from versioned JSON, returning an error on invalid input.
    pub fn from_save_json(json: &str) -> Result<Self, String> {
        let data = SaveData::from_json(json)?;
        let upgrades = UpgradeState {
            trampoline: data.trampoline,
            bounce_value: data.bounce_value,
            enclosure: data.enclosure,
            spawn_ball: data.spawn_ball.min(MAX_SPAWN_BALL_LEVEL),
            tap_power: data.tap_power,
        };

        let ball_count = 1 + upgrades.spawn_ball;
        let trampoline_level = upgrades.trampoline;
        let launch_speed = upgrades.trampoline_launch_speed();
        let has_side_walls = upgrades.has_side_walls();

        let mut balls = Vec::with_capacity(ball_count as usize);
        let mut first = spawn_initial_ball();
        if trampoline_level >= 1 {
            first.vy = -launch_speed;
        }
        if has_side_walls {
            first.vx = initial_box_vx(0, deterministic_sign(0));
        }
        balls.push(first);
        for idx in 1..ball_count {
            balls.push(spawn_extra_ball(
                idx,
                trampoline_level,
                launch_speed,
                has_side_walls,
            ));
        }

        Ok(Self {
            chamber_mode: data.chamber_mode,
            energy: data.energy,
            total_energy: data.total_energy,
            total_bounces: data.total_bounces,
            upgrades,
            balls,
            eps: RollingEps::default(),
            trampoline_flex: 0.0,
            trampoline_flex_vel: 0.0,
            trampoline_hit_x: 0.5,
        })
    }

    /// Restores from save JSON or falls back to a fresh default simulation on error.
    pub fn load_or_default(json: &str) -> Self {
        Self::from_save_json(json).unwrap_or_default()
    }

    /// Resets the simulation back to its initial state.
    pub fn reset(&mut self) {
        *self = Self::new();
    }
}

impl Default for Simulation {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seed_energy(sim: &mut Simulation, amount: f64) {
        sim.energy += amount;
        sim.total_energy += amount;
    }

    #[test]
    fn initial_state_and_idle_rest_without_taps() {
        let mut sim = Simulation::default();
        assert_eq!(sim.chamber_mode(), ChamberMode::VerticalBounce);
        assert_eq!(sim.energy(), 0.0);
        assert_eq!(sim.total_energy(), 0.0);
        assert_eq!(sim.total_bounces(), 0);
        assert_eq!(sim.energy_per_sec(), 0.0);
        assert_eq!(sim.bounce_value(), 1.0);
        assert_eq!(sim.trampoline_level(), 0);
        assert_eq!(sim.trampoline_flex(), 0.0);
        assert!((sim.trampoline_hit_x() - 0.5).abs() < 1e-6);
        assert_eq!(sim.enclosure_level(), 0);
        assert_eq!(sim.ceiling_y(), None);
        assert!(!sim.has_side_walls());
        assert_eq!(sim.affordable_upgrade_count(), 0);
        assert!((sim.floor_y() - FLOOR_Y).abs() < 1e-6);
        assert!((sim.box_left_x() - BOX_LEFT_X).abs() < 1e-6);
        assert!((sim.box_right_x() - BOX_RIGHT_X).abs() < 1e-6);

        let balls = sim.balls();
        assert_eq!(balls.len(), 1);
        assert_eq!(balls[0].id, 0);
        assert!((balls[0].x - 0.5).abs() < 1e-6);
        assert!((balls[0].y - (FLOOR_Y - BALL_RADIUS)).abs() < 1e-6);
        assert_eq!(balls[0].vx, 0.0);
        assert_eq!(balls[0].vy, 0.0);
        assert!((balls[0].radius - BALL_RADIUS).abs() < 1e-6);

        assert_eq!(WallSide::Left.as_u8(), 0);
        assert_eq!(WallSide::Right.as_u8(), 1);
        assert_eq!(WallSide::Top.as_u8(), 2);
        assert_eq!(WallSide::Bottom.as_u8(), 3);

        for id in UpgradeId::ALL {
            assert_eq!(UpgradeId::from_key(id.as_key()), Some(id));
        }
        assert_eq!(UpgradeId::from_key("unknown"), None);
        assert_eq!(UpgradeId::from_key("kinetic_speed"), None);
        assert_eq!(UpgradeId::from_key("harmonic_tap"), None);

        // Stepping 5s with no taps produces 0 bounces and 0 energy.
        for _ in 0..300 {
            let out = sim.step(1.0 / 60.0);
            assert!(out.bounces.is_empty());
        }
        assert_eq!(sim.total_bounces(), 0);
        assert_eq!(sim.energy(), 0.0);
        assert_eq!(sim.balls()[0].vx, 0.0);
        assert_eq!(sim.balls()[0].vy, 0.0);
        assert!((sim.balls()[0].y - (FLOOR_Y - BALL_RADIUS)).abs() < 1e-6);

        // Ignores NaN / negative dt without mutating state.
        let before = sim.balls()[0];
        assert!(sim.step(f32::NAN).bounces.is_empty());
        assert!(sim.step(-0.5).bounces.is_empty());
        assert_eq!(sim.balls()[0], before);
    }

    #[test]
    fn manual_tap_arcs_under_gravity_bounces_on_floor_and_settles() {
        let mut sim = Simulation::new();
        let shock = sim.tap(2.0, -1.0);
        assert_eq!(shock.x, 1.0);
        assert_eq!(shock.y, 0.0);
        assert!((shock.radius - 0.22).abs() < 1e-6);
        assert!((shock.energy_gained - 1.0).abs() < 1e-9);
        assert!((sim.energy() - 1.0).abs() < 1e-9);

        // Orb is launched upward with negative vy and boosted flash.
        assert!((sim.balls()[0].vy - (-1.24)).abs() < 1e-6);
        assert!((sim.balls()[0].flash - 0.85).abs() < 1e-6);

        let mut min_y = sim.balls()[0].y;
        let mut floor_bounces = 0usize;
        for _ in 0..300 {
            let out = sim.step(1.0 / 60.0);
            min_y = min_y.min(sim.balls()[0].y);
            for b in &out.bounces {
                assert_eq!(b.wall, WallSide::Bottom);
                assert!((b.energy_gained - 1.0).abs() < 1e-9);
                floor_bounces += 1;
            }
        }

        // Orb rose significantly upward, bounced at least twice, and settled back to rest.
        assert!(min_y < 0.5);
        assert!(floor_bounces >= 2);
        assert_eq!(sim.total_bounces(), floor_bounces as u64);
        assert!((sim.energy() - (1.0 + floor_bounces as f64)).abs() < 1e-9);
        let settled = sim.balls()[0];
        assert!((settled.y - (FLOOR_Y - BALL_RADIUS)).abs() < 1e-5);
        assert_eq!(settled.vy, 0.0);
    }

    #[test]
    fn trampoline_unlock_launches_orb_and_produces_perpetual_bounces_and_flex() {
        let mut sim = Simulation::new();
        seed_energy(&mut sim, 10.0);

        let views_before = sim.upgrades();
        let tramp_before = views_before
            .iter()
            .find(|v| v.id == UpgradeId::Trampoline)
            .unwrap();
        assert!(tramp_before.is_unlock);
        assert_eq!(tramp_before.effect_label, "Unlock Auto-Bounce");
        assert!(tramp_before.can_afford);

        assert!(sim.buy_upgrade(UpgradeId::Trampoline));
        assert_eq!(sim.trampoline_level(), 1);
        assert!(sim.balls()[0].vy < -1.3);

        let views_after = sim.upgrades();
        let tramp_after = views_after
            .iter()
            .find(|v| v.id == UpgradeId::Trampoline)
            .unwrap();
        assert!(!tramp_after.is_unlock);
        assert_eq!(tramp_after.effect_label, "Auto • 1.00x");

        // Run 15+ seconds (960 frames @ 60Hz = 16s) with zero manual taps.
        let mut saw_positive_flex = false;
        let mut saw_negative_rebound_flex = false;
        let mut bottom_bounces = 0usize;
        for _ in 0..960 {
            let out = sim.step(1.0 / 60.0);
            for b in &out.bounces {
                assert_eq!(b.wall, WallSide::Bottom);
                bottom_bounces += 1;
            }
            let flex = sim.trampoline_flex();
            if flex > 0.05 {
                saw_positive_flex = true;
            }
            if flex < -0.001 {
                saw_negative_rebound_flex = true;
            }
            assert!(flex.abs() <= 1.2);
        }

        assert!(
            bottom_bounces >= 10,
            "expected continuous auto-bounces over 16s, got {bottom_bounces}"
        );
        assert!(saw_positive_flex);
        assert!(saw_negative_rebound_flex);
        assert!(sim.energy() >= 10.0);
        assert!(sim.energy_per_sec() > 0.0);
        assert!((sim.trampoline_hit_x() - 0.5).abs() < 1e-6);
    }

    #[test]
    fn enclosure_lv1_ceiling_causes_top_bounces() {
        let mut sim = Simulation::new();
        seed_energy(&mut sim, 100.0);
        assert!(sim.buy_upgrade(UpgradeId::Trampoline));

        let enc_v0 = sim
            .upgrades()
            .into_iter()
            .find(|v| v.id == UpgradeId::Enclosure)
            .unwrap();
        assert!(enc_v0.is_unlock);
        assert_eq!(enc_v0.effect_label, "Unlock Ceiling");
        assert!((enc_v0.cost - 60.0).abs() < 1e-9);

        assert!(sim.buy_upgrade(UpgradeId::Enclosure));
        assert_eq!(sim.enclosure_level(), 1);
        assert_eq!(sim.ceiling_y(), Some(0.34));
        assert!(!sim.has_side_walls());

        let enc_v1 = sim
            .upgrades()
            .into_iter()
            .find(|v| v.id == UpgradeId::Enclosure)
            .unwrap();
        assert!(enc_v1.is_unlock);
        assert_eq!(enc_v1.effect_label, "Unlock Full Box");
        assert!((enc_v1.cost - 160.0).abs() < 1e-9);

        let mut top_bounces = 0usize;
        let mut bottom_bounces = 0usize;
        for _ in 0..600 {
            let out = sim.step(1.0 / 60.0);
            for b in &out.bounces {
                match b.wall {
                    WallSide::Top => {
                        assert!((b.energy_gained - 1.35).abs() < 1e-9);
                        top_bounces += 1;
                    }
                    WallSide::Bottom => {
                        bottom_bounces += 1;
                    }
                    WallSide::Left | WallSide::Right => {
                        panic!("side walls should not be active at Enclosure Lv 1");
                    }
                }
            }
        }
        assert!(top_bounces >= 4);
        assert!(bottom_bounces >= 4);
    }

    #[test]
    fn enclosure_lv2_full_box_and_zero_tunneling_at_extreme_levels() {
        let mut sim = Simulation::new();
        seed_energy(&mut sim, 1e18);
        assert!(sim.buy_upgrade(UpgradeId::Trampoline));
        assert!(sim.buy_upgrade(UpgradeId::Enclosure));
        assert!(sim.buy_upgrade(UpgradeId::Enclosure));
        assert_eq!(sim.enclosure_level(), 2);
        assert!(sim.has_side_walls());
        assert_eq!(sim.ceiling_y(), Some(0.34));
        assert!(sim.balls()[0].vx.abs() >= 0.28);

        let enc_v2 = sim
            .upgrades()
            .into_iter()
            .find(|v| v.id == UpgradeId::Enclosure)
            .unwrap();
        assert!(!enc_v2.is_unlock);
        assert_eq!(enc_v2.effect_label, "Box • 1.65x");

        // Push Trampoline and Enclosure very high to test overdrive and zero tunneling.
        for _ in 0..20 {
            assert!(sim.buy_upgrade(UpgradeId::Trampoline));
            assert!(sim.buy_upgrade(UpgradeId::Enclosure));
        }
        let cy = sim.ceiling_y().expect("ceiling active");
        assert!((cy - 0.44).abs() < 1e-6);

        let mut saw_left = false;
        let mut saw_right = false;
        let mut saw_top = false;
        let mut saw_bottom = false;

        for i in 0..300 {
            if i % 30 == 0 {
                sim.tap(0.3, 0.6);
            }
            // Oversized dt > 0.1 tests clamping + substepping together.
            let out = sim.step(0.5);
            for b in &out.bounces {
                match b.wall {
                    WallSide::Left => saw_left = true,
                    WallSide::Right => saw_right = true,
                    WallSide::Top => saw_top = true,
                    WallSide::Bottom => saw_bottom = true,
                }
            }
            let ball = &sim.balls()[0];
            assert!(ball.x >= BOX_LEFT_X + BALL_RADIUS - 1e-6);
            assert!(ball.x <= BOX_RIGHT_X - BALL_RADIUS + 1e-6);
            assert!(ball.y >= cy + BALL_RADIUS - 1e-6);
            assert!(ball.y <= FLOOR_Y - BALL_RADIUS + 1e-6);
            assert!(ball.vx.is_finite() && ball.vy.is_finite());
        }

        assert!(saw_left || saw_right);
        assert!(saw_top);
        assert!(saw_bottom);
        assert!(sim.trampoline_hit_x() >= BOX_LEFT_X && sim.trampoline_hit_x() <= BOX_RIGHT_X);
    }

    #[test]
    fn spawn_ball_spread_and_max_cap() {
        let mut sim = Simulation::new();
        seed_energy(&mut sim, 1e16);
        assert!(sim.buy_upgrade(UpgradeId::Trampoline));

        for expected_count in 2..=24 {
            assert!(sim.buy_upgrade(UpgradeId::SpawnBall));
            assert_eq!(sim.balls().len(), expected_count);
        }

        let energy_at_cap = sim.energy();
        assert!(!sim.buy_upgrade(UpgradeId::SpawnBall));
        assert_eq!(sim.balls().len(), 24);
        assert_eq!(sim.energy(), energy_at_cap);

        // Verify all 24 balls sit in [0.22, 0.78] at distinct X positions.
        let mut xs: Vec<f32> = sim.balls().iter().map(|b| b.x).collect();
        for &x in &xs {
            assert!((0.22..=0.78).contains(&x));
        }
        xs.sort_by(|a, b| a.total_cmp(b));
        for pair in xs.windows(2) {
            assert!(
                (pair[1] - pair[0]).abs() > 1e-3,
                "expected distinct ball X positions, found {:?}",
                pair
            );
        }

        let spawn_view = sim
            .upgrades()
            .into_iter()
            .find(|v| v.id == UpgradeId::SpawnBall)
            .unwrap();
        assert!(spawn_view.is_maxed);
        assert!(!spawn_view.can_afford);
        assert_eq!(spawn_view.effect_label, "24 / 24 orbs");
        assert_eq!(spawn_view.cost_formatted, "MAX");
    }

    #[test]
    fn affordable_upgrade_count_tracks_affordability_and_maxed_state() {
        let mut sim = Simulation::new();
        assert_eq!(sim.affordable_upgrade_count(), 0);

        // Costs at Lv 0: Trampoline=10, BounceValue=15, TapPower=20, SpawnBall=35, Enclosure=60.
        seed_energy(&mut sim, 10.0);
        assert_eq!(sim.affordable_upgrade_count(), 1);

        seed_energy(&mut sim, 5.0); // 15.0
        assert_eq!(sim.affordable_upgrade_count(), 2);

        seed_energy(&mut sim, 5.0); // 20.0
        assert_eq!(sim.affordable_upgrade_count(), 3);

        seed_energy(&mut sim, 15.0); // 35.0
        assert_eq!(sim.affordable_upgrade_count(), 4);

        seed_energy(&mut sim, 25.0); // 60.0
        assert_eq!(sim.affordable_upgrade_count(), 5);

        // Max out SpawnBall with huge energy: maxed upgrade must NOT count as affordable.
        seed_energy(&mut sim, 1e16);
        for _ in 0..23 {
            assert!(sim.buy_upgrade(UpgradeId::SpawnBall));
        }
        assert_eq!(sim.affordable_upgrade_count(), 4);
    }

    #[test]
    fn save_v2_round_trip_and_v1_or_corrupt_rejection() {
        let mut sim = Simulation::new();
        seed_energy(&mut sim, 10_000.0);
        assert!(sim.buy_upgrade(UpgradeId::Trampoline));
        assert!(sim.buy_upgrade(UpgradeId::Trampoline));
        assert!(sim.buy_upgrade(UpgradeId::BounceValue));
        assert!(sim.buy_upgrade(UpgradeId::Enclosure));
        assert!(sim.buy_upgrade(UpgradeId::Enclosure));
        assert!(sim.buy_upgrade(UpgradeId::SpawnBall));
        assert!(sim.buy_upgrade(UpgradeId::TapPower));

        for _ in 0..90 {
            sim.step(1.0 / 60.0);
        }

        let json = sim.to_save_json().expect("serialize v2 save");
        let restored = Simulation::from_save_json(&json).expect("deserialize v2 save");

        assert_eq!(restored.chamber_mode(), ChamberMode::VerticalBounce);
        assert!((restored.energy() - sim.energy()).abs() < 1e-9);
        assert!((restored.total_energy() - sim.total_energy()).abs() < 1e-9);
        assert_eq!(restored.total_bounces(), sim.total_bounces());
        assert_eq!(restored.trampoline_level(), 2);
        assert_eq!(restored.enclosure_level(), 2);
        assert_eq!(restored.balls().len(), 2);
        assert!((restored.bounce_value() - sim.bounce_value()).abs() < 1e-9);
        assert_eq!(restored.upgrades(), sim.upgrades());

        // Rejects v1 save schema cleanly and falls back safely via load_or_default.
        let v1_save = r#"{
            "version": 1,
            "chamber_mode": "ZeroG",
            "energy": 500.0,
            "total_energy": 500.0,
            "total_bounces": 42,
            "bounce_value": 2,
            "kinetic_speed": 1,
            "spawn_ball": 3,
            "harmonic_tap": 1
        }"#;
        assert!(Simulation::from_save_json(v1_save).is_err());
        let fallback_v1 = Simulation::load_or_default(v1_save);
        assert_eq!(fallback_v1.energy(), 0.0);
        assert_eq!(fallback_v1.trampoline_level(), 0);
        assert_eq!(fallback_v1.balls().len(), 1);

        // Rejects corrupt JSON and wrong version.
        assert!(Simulation::from_save_json("{corrupt").is_err());
        let bad_ver = json.replace("\"version\":2", "\"version\":99");
        assert!(Simulation::from_save_json(&bad_ver).is_err());

        let fallback_corrupt = Simulation::load_or_default("not-json");
        assert_eq!(fallback_corrupt.energy(), 0.0);
        assert_eq!(fallback_corrupt.balls().len(), 1);

        // Reset returns to clean initial state.
        let mut to_reset = restored;
        to_reset.reset();
        assert_eq!(to_reset.energy(), 0.0);
        assert_eq!(to_reset.total_bounces(), 0);
        assert_eq!(to_reset.trampoline_level(), 0);
        assert_eq!(to_reset.enclosure_level(), 0);
        assert_eq!(to_reset.balls().len(), 1);
    }

    #[test]
    fn spring_decays_to_zero_when_idle_and_tap_power_scales() {
        let mut sim = Simulation::new();
        seed_energy(&mut sim, 100.0);
        assert!(sim.buy_upgrade(UpgradeId::TapPower));
        let tap_ev = sim.tap(0.5, 0.5);
        // base_bounce_value = 1.0, TapPower Lv 1 => 1.0 * (1 + 0.85) = 1.85.
        assert!((tap_ev.energy_gained - 1.85).abs() < 1e-9);
        assert!((sim.balls()[0].vy - (-1.32)).abs() < 1e-6);

        // Verify spring decays cleanly to 0.0 if directly perturbed and stepped.
        sim.trampoline_flex_vel = 5.0;
        for _ in 0..240 {
            sim.step(1.0 / 60.0);
        }
        assert_eq!(sim.trampoline_flex(), 0.0);
    }
}
