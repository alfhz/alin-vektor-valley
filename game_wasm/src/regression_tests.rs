// Test tambahan dipisah supaya blok test matematika asli tetap utuh.
use super::*;
use crate::world::SPAWN;

fn assert_vec_close(actual: Vec2, expected: Vec2) {
    assert!(
        (actual.x - expected.x).abs() < 1e-5,
        "{actual:?} != {expected:?}"
    );
    assert!(
        (actual.y - expected.y).abs() < 1e-5,
        "{actual:?} != {expected:?}"
    );
}

#[test]
fn normalization_handles_tiny_vectors_and_the_exact_threshold() {
    assert_eq!(Vec2::new(1e-8, -1e-8).normalize(), Vec2::new(0.0, 0.0));
    assert_vec_close(Vec2::new(1e-6, 0.0).normalize(), Vec2::new(1.0, 0.0));
    assert_vec_close(Vec2::new(3.0, 4.0).normalize(), Vec2::new(0.6, 0.8));
}

#[test]
fn projection_guards_tiny_axes_and_supports_non_unit_normals() {
    let velocity = Vec2::new(3.0, -1.0);
    assert_eq!(
        velocity.project_onto(Vec2::new(1e-8, 0.0)),
        Vec2::new(0.0, 0.0)
    );
    assert_vec_close(
        velocity.project_onto(Vec2::new(1e-6, 0.0)),
        Vec2::new(3.0, 0.0),
    );
    let normal = Vec2::new(2.0, 2.0);
    assert_vec_close(velocity.project_onto(normal), Vec2::new(1.0, 1.0));
    let slide = velocity.slide_along_wall(normal);
    assert_vec_close(slide, Vec2::new(2.0, -2.0));
    assert!(slide.dot(normal).abs() < 1e-5);
}

#[test]
fn sight_includes_range_and_fov_boundaries_with_non_unit_facing() {
    let origin = Vec2::new(0.0, 0.0);
    let facing = Vec2::new(10.0, 0.0);
    assert!(trainer_can_see(
        origin,
        facing,
        Vec2::new(72.0, 0.0),
        72.0,
        90.0
    ));
    assert!(!trainer_can_see(
        origin,
        facing,
        Vec2::new(72.01, 0.0),
        72.0,
        90.0
    ));
    assert!(trainer_can_see(
        origin,
        facing,
        Vec2::new(20.0, 20.0),
        72.0,
        90.0
    ));
    assert!(!trainer_can_see(
        origin,
        facing,
        Vec2::new(20.0, 20.01),
        72.0,
        90.0
    ));
}

#[test]
fn sight_handles_nearby_players_zero_facing_and_invalid_range() {
    let origin = Vec2::new(0.0, 0.0);
    let zero = Vec2::new(0.0, 0.0);
    assert!(trainer_can_see(origin, zero, origin, 0.0, 60.0));
    // Jarak di antara EPSILON dan 1e-6 tetap dianggap berimpit.
    assert!(trainer_can_see(
        origin,
        zero,
        Vec2::new(5e-7, 0.0),
        72.0,
        60.0
    ));
    assert!(!trainer_can_see(
        origin,
        zero,
        Vec2::new(1.0, 0.0),
        72.0,
        180.0
    ));
    assert!(!trainer_can_see(
        origin,
        Vec2::new(1.0, 0.0),
        origin,
        -1.0,
        60.0
    ));
}

#[test]
fn grass_movement_normalizes_diagonal_input_and_stops_without_input() {
    let mut engine = GameEngine::new(SPAWN.x, SPAWN.y);
    engine.set_input(BTN_UP | BTN_RIGHT);
    engine.update();
    assert!((engine.player_vel.norm() - 1.5).abs() < 1e-5);
    let position = engine.player_pos;
    engine.set_input(0);
    engine.update();
    assert_eq!(engine.player_pos, position);
    assert_eq!(engine.player_vel, Vec2::new(0.0, 0.0));
}

#[test]
fn ice_preserves_momentum_and_interpolates_reversed_input() {
    let mut engine = GameEngine::new(64.0, 48.0);
    assert_eq!(world::tile_at(engine.level.map, 72.0, 56.0), ICE);
    engine.player_vel = Vec2::new(1.0, 0.0);
    engine.update();
    assert_vec_close(engine.player_pos, Vec2::new(65.0, 48.0));
    assert_vec_close(engine.player_vel, Vec2::new(1.0, 0.0));
    engine.set_input(BTN_LEFT);
    engine.update();
    assert_vec_close(engine.player_vel, Vec2::new(0.74, 0.0));
    assert_vec_close(engine.player_pos, Vec2::new(65.74, 48.0));
}

#[test]
fn diagonal_collision_keeps_tangential_motion() {
    let mut engine = GameEngine::new(14.0, 80.0);
    engine.set_input(BTN_LEFT | BTN_DOWN);
    engine.update();
    assert_eq!(engine.player_pos.x, 14.0);
    assert!(engine.player_pos.y > 80.0);
    assert_eq!(engine.player_vel.x, 0.0);
    assert!(engine.player_vel.y > 0.0);
    assert!(!engine.hits_wall(engine.player_pos.x, engine.player_pos.y));
}

#[test]
fn wind_accumulates_once_before_motion_and_respects_wall_sliding() {
    let mut engine = GameEngine::new(192.0, 64.0);
    engine.update();
    assert_vec_close(engine.player_vel, Vec2::new(0.12, 0.0));
    assert_vec_close(engine.player_pos, Vec2::new(192.12, 64.0));
    engine.update();
    assert_vec_close(engine.player_vel, Vec2::new(0.2256, 0.0));
    assert_vec_close(engine.player_pos, Vec2::new(192.3456, 64.0));

    engine.load_stage(2, 176.0, 80.0);
    engine.update();
    assert_vec_close(engine.player_vel, Vec2::new(0.12, 0.0));
    engine.player_pos = Vec2::new(210.0, 80.0);
    engine.player_vel = Vec2::new(wind::MAX_SPEED, 1.0);
    engine.update_player_velocity(Vec2::new(0.0, 0.0), WIND_ZONE);
    assert!(engine.player_vel.norm() <= wind::MAX_SPEED + 1e-5);
    engine.move_player();
    assert_eq!(engine.player_pos.x, 210.0);
    assert!(engine.player_pos.y > 80.0);
    assert_eq!(engine.player_vel.x, 0.0);
    assert!(!engine.hits_wall(engine.player_pos.x, engine.player_pos.y));
}

#[test]
fn patrols_complete_two_round_trips_without_entering_map_walls() {
    let mut engine = GameEngine::new(SPAWN.x, SPAWN.y);
    let start = engine.trainer_pos;
    // Jalur A 32 px -> 128 update/pulang-pergi, B 80 px -> 320.
    // 640 update memuat setidaknya dua pulang-pergi kedua Trainer.
    for _ in 0..640 {
        engine.update_trainers();
        for pos in engine.trainer_pos {
            assert!(!engine.hits_wall(pos.x, pos.y));
        }
        assert!(!engine.is_spotted(), "Spawn harus aman dari kedua patroli");
    }
    assert_eq!(engine.trainer_pos, start);
    assert_eq!(engine.get_spotted_count(), 0);
}

#[test]
fn engine_uses_different_fov_for_each_trainer() {
    let mut engine = GameEngine::new(SPAWN.x, SPAWN.y);
    engine.trainer_pos = [Vec2::new(32.0, 32.0); 2];
    engine.trainer_dir = [Vec2::new(1.0, 0.0); 2];
    engine.player_pos = Vec2::new(52.0, 48.0); // sekitar 39 derajat
    engine.update_detection();
    assert_eq!(engine.trainer_seen, [false, true]);
    assert!(engine.is_spotted());
}

#[test]
fn count_restores_then_counts_episodes_across_both_trainers() {
    let mut engine = GameEngine::new(SPAWN.x, SPAWN.y);
    engine.trainer_pos = [Vec2::new(32.0, 32.0), Vec2::new(32.0, 40.0)];
    engine.trainer_dir = [Vec2::new(1.0, 0.0); 2];
    engine.player_pos = Vec2::new(52.0, 32.0);
    engine.set_spotted_count(7);
    assert_eq!(engine.get_spotted_count(), 7);
    assert!(!engine.is_spotted());
    engine.update_detection();
    assert_eq!(engine.trainer_seen, [true, true]);
    assert_eq!(engine.get_spotted_count(), 8);
    engine.update_detection();
    assert_eq!(engine.get_spotted_count(), 8);

    engine.player_pos = Vec2::new(52.0, 52.0);
    engine.update_detection();
    assert_eq!(engine.trainer_seen, [false, true]);
    assert_eq!(engine.get_spotted_count(), 8);
    engine.player_pos = Vec2::new(120.0, 128.0);
    engine.update_detection();
    assert!(!engine.is_spotted());
    engine.player_pos = Vec2::new(52.0, 32.0);
    engine.update_detection();
    assert_eq!(engine.get_spotted_count(), 9);

    engine.set_spotted_count(u32::MAX);
    engine.spotted = false;
    engine.update_detection();
    assert_eq!(engine.get_spotted_count(), u32::MAX);
}

#[test]
fn invalid_saved_positions_fall_back_to_spawn() {
    for (x, y) in [
        (f32::NAN, 32.0),
        (32.0, f32::INFINITY),
        (-100.0, 0.0),
        (240.0, 160.0),
    ] {
        let engine = GameEngine::new(x, y);
        assert_eq!((engine.get_pos_x(), engine.get_pos_y()), (SPAWN.x, SPAWN.y));
    }
}

#[test]
fn goal_stays_reached_after_leaving_it_and_vector_flag_has_no_physics_effect() {
    let goal = Vec2::new((GOAL.0 * TILE_SIZE) as f32, (GOAL.1 * TILE_SIZE) as f32);
    let mut engine = GameEngine::new(goal.x, goal.y);
    assert!(engine.has_reached_goal());
    engine.player_pos = SPAWN;
    let velocity = engine.player_vel;
    engine.set_spotted_count(9);
    engine.set_show_vectors(false);
    assert!(!engine.show_vectors);
    assert_eq!(engine.player_pos, SPAWN);
    assert_eq!(engine.player_vel, velocity);
    assert_eq!(engine.get_spotted_count(), 9);
    engine.update();
    assert!(engine.has_reached_goal());
    engine.set_show_vectors(true);
    assert!(engine.show_vectors);
}
