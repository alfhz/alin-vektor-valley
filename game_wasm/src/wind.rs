use crate::linalg::Vec2;

const WIND: Vec2 = Vec2 { x: 0.12, y: 0.0 };
const STEERING: f32 = 0.12;
const TARGET_SPEED: f32 = 1.6;
pub(crate) const MAX_SPEED: f32 = 2.4;

pub fn update_wind_velocity(current: Vec2, input: Vec2) -> Vec2 {
    let target = input.normalize().scale(TARGET_SPEED);
    let velocity = current.add(target.sub(current).scale(STEERING)).add(WIND);
    if velocity.norm() > MAX_SPEED {
        velocity.normalize().scale(MAX_SPEED)
    } else {
        velocity
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settle(input: Vec2, initial: Vec2) -> Vec2 {
        (0..100).fold(initial, |velocity, _| update_wind_velocity(velocity, input))
    }

    #[test]
    fn wind_drifts_when_idle_and_accelerates_downwind() {
        let idle = settle(Vec2::new(0.0, 0.0), Vec2::new(0.0, 0.0));
        assert!((idle.x - 1.0).abs() < 1e-4);
        let right = settle(Vec2::new(1.0, 0.0), idle);
        assert!((right.x - MAX_SPEED).abs() < 1e-4);
    }

    #[test]
    fn reversing_into_headwind_takes_time_but_can_make_progress() {
        let left = Vec2::new(-1.0, 0.0);
        let moving_right = Vec2::new(2.0, 0.0);
        assert!(update_wind_velocity(moving_right, left).x > 0.0);
        let against = settle(left, moving_right);
        assert!((against.x + 0.6).abs() < 1e-4);
    }
}
