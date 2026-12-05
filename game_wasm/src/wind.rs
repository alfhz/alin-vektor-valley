use crate::linalg::Vec2;

/// Gaya dorong angin per update (piksel / update^2), diekspor untuk rendering panah.
pub const WIND: Vec2 = Vec2 { x: 0.04, y: 0.0 };
pub const MAX_WIND_SPEED: f32 = 2.4;
const WIND_TARGET_SPEED: f32 = 1.6;
const WIND_ACCEL_ALPHA: f32 = 0.1;

fn vec_norm(v: Vec2) -> f32 {
    (v.x * v.x + v.y * v.y).sqrt()
}

fn vec_normalize(v: Vec2) -> Vec2 {
    let n = vec_norm(v);
    if n < 1e-6 {
        Vec2::new(0.0, 0.0)
    } else {
        Vec2::new(v.x / n, v.y / n)
    }
}

/// Menghitung kecepatan baru pemain saat berada di tile zona angin (tile 3).
/// Tidak mengubah posisi atau menyelesaikan tabrakan.
pub fn update_wind_velocity(current: Vec2, input: Vec2) -> Vec2 {
    let base = if vec_norm(input) > 0.0 {
        let target = vec_normalize(input).scale(WIND_TARGET_SPEED);
        current.add(target.sub(current).scale(WIND_ACCEL_ALPHA))
    } else {
        current
    };

    let with_wind = base.add(WIND);
    let speed = vec_norm(with_wind);
    if speed > MAX_WIND_SPEED {
        vec_normalize(with_wind).scale(MAX_WIND_SPEED)
    } else {
        with_wind
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wind_drift_no_input() {
        let v0 = Vec2::new(0.0, 0.0);
        let no_input = Vec2::new(0.0, 0.0);

        let v1 = update_wind_velocity(v0, no_input);
        assert!((v1.x - 0.04).abs() < 1e-6 && v1.y.abs() < 1e-6);

        let v2 = update_wind_velocity(v1, no_input);
        assert!((v2.x - 0.08).abs() < 1e-6 && v2.y.abs() < 1e-6);
    }

    #[test]
    fn test_wind_speed_cap() {
        let mut v = Vec2::new(0.0, 0.0);
        let no_input = Vec2::new(0.0, 0.0);

        for _ in 0..100 {
            v = update_wind_velocity(v, no_input);
            assert!(vec_norm(v) <= MAX_WIND_SPEED + 1e-6);
        }
        assert!((vec_norm(v) - MAX_WIND_SPEED).abs() < 1e-5);
        assert!((v.x - MAX_WIND_SPEED).abs() < 1e-5);
        assert!(v.y.abs() < 1e-6);
    }

    #[test]
    fn test_wind_opposing_input_changes_resultant() {
        let current = Vec2::new(0.0, 0.0);
        let left_input = Vec2::new(-1.0, 0.0);
        // target = (-1.6, 0), interp 0.1 => (-0.16, 0), + (0.04, 0) = (-0.12, 0)
        let v = update_wind_velocity(current, left_input);
        assert!((v.x - (-0.12)).abs() < 1e-6 && v.y.abs() < 1e-6);

        // Melawan angin saat sedang terdorong ke kanan: kecepatan berkurang, tapi tetap dipengaruhi angin
        let drifting_right = Vec2::new(1.0, 0.0);
        let v_against = update_wind_velocity(drifting_right, left_input);
        // 1.0 + 0.1 * (-1.6 - 1.0) + 0.04 = 1.0 - 0.26 + 0.04 = 0.78
        assert!((v_against.x - 0.78).abs() < 1e-6 && v_against.y.abs() < 1e-6);
    }
}
