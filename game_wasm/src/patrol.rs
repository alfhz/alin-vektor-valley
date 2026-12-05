use crate::linalg::Vec2;

pub const PATROL_SPEED: f32 = 0.5; // piksel per update

/// Satu langkah patroli. Mengembalikan (pos_baru, dir_baru, menuju_p2_baru).
pub fn patrol_step(pos: Vec2, p1: Vec2, p2: Vec2, to_p2: bool, speed: f32)
    -> (Vec2, Vec2, bool)
{
    let target = if to_p2 { p2 } else { p1 };
    let diff = target.sub(pos);            // vektor selisih
    if diff.norm() <= speed {              // sampai: tempel ke titik, balik arah
        let next_to_p2 = !to_p2;
        let next = if next_to_p2 { p2 } else { p1 };
        let dir = next.sub(target).normalize();
        return (target, dir, next_to_p2);
    }
    let dir = diff.normalize();            // vektor satuan arah gerak
    (pos.add(dir.scale(speed)), dir, to_p2)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bergerak_ke_p2() {
        let (p, d, f) = patrol_step(Vec2::new(0.0, 0.0), Vec2::new(0.0, 0.0), Vec2::new(10.0, 0.0), true, 0.5);
        assert!((p.x - 0.5).abs() < 1e-6 && d.x == 1.0 && f);
    }
    #[test]
    fn berbalik_di_ujung() {
        let (p, d, f) = patrol_step(Vec2::new(9.8, 0.0), Vec2::new(0.0, 0.0), Vec2::new(10.0, 0.0), true, 0.5);
        assert!(p.x == 10.0 && d.x == -1.0 && !f);
    }
    #[test]
    fn jalur_vertikal() {
        let (_, d, _) = patrol_step(Vec2::new(0.0, 0.0), Vec2::new(0.0, 0.0), Vec2::new(0.0, 10.0), true, 0.5);
        assert!(d.x == 0.0 && d.y == 1.0);
    }
}
