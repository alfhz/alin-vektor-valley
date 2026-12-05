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
