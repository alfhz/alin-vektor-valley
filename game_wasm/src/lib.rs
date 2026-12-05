mod linalg;
mod patrol;
mod wind;
mod world;

#[cfg(test)]
mod regression_tests;

use crate::patrol::{patrol_step, PATROL_SPEED};
use crate::world::{Level, COLS, ICE, ROWS, TILE_SIZE, WALL, WIND_ZONE};
use linalg::{trainer_can_see, Vec2};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

const WIDTH: usize = COLS * TILE_SIZE;
const HEIGHT: usize = ROWS * TILE_SIZE;
const BTN_UP: u8 = 1 << 0;
const BTN_DOWN: u8 = 1 << 1;
const BTN_LEFT: u8 = 1 << 2;
const BTN_RIGHT: u8 = 1 << 3;
const CENTER: Vec2 = Vec2 { x: 8.0, y: 8.0 };
const CAPSULE_RANGE: f32 = 52.0;
const CAPSULE_SPEED: f32 = 4.0;
const FINAL_STAGE: u8 = 3;
const WIND_ZONE: u8 = 3;
const TRAINER_RANGE: f32 = 72.0;
const TRAINER_FOV: [f32; 2] = [60.0, 90.0];

struct Capsule {
    position: Vec2,
    direction: Vec2,
    remaining: f32,
}


#[allow(dead_code)]
#[derive(Serialize, Deserialize)]
pub struct SaveState {
    pub pos_x: f32,
    pub pos_y: f32,
    pub map_id: String,
}

#[wasm_bindgen]
pub struct GameEngine {
    buffer: Vec<u8>,
    player_pos: Vec2,
    player_vel: Vec2,
    trainer_pos: [Vec2; 2],
    trainer_dir: [Vec2; 2],
    trainer_to_p2: [bool; 2],
    trainer_seen: [bool; 2],
    stage: u8,
    level: Level,
    facing: Vec2,
    throw_requested: bool,
    capsule: Option<Capsule>,
    spotted: bool,
    spotted_count: u32,
    show_vectors: bool,
    input_mask: u8,
}

#[wasm_bindgen]
impl GameEngine {
    #[wasm_bindgen(constructor)]
    pub fn new(pos_x: f32, pos_y: f32) -> Self {
        let mut engine = Self {
            buffer: vec![0; WIDTH * HEIGHT * 4],
            player_pos: Vec2::new(pos_x, pos_y),
            player_vel: Vec2::new(0.0, 0.0),
            trainer_pos: [Vec2::new(0.0, 0.0); 2],
            trainer_dir: [Vec2::new(0.0, 0.0); 2],
            trainer_to_p2: [true, true],
            trainer_seen: [false, false],
            spotted: false,
            spotted_count: 0,
            show_vectors: true,
            goal_reached: false,
            stage: 1,
            level: world::level(1),
            facing: Vec2::new(1.0, 0.0),
            throw_requested: false,
            capsule: None,
            input_mask: 0,
        };
        engine.load_stage(1, pos_x, pos_y);
        engine
    }

    pub fn load_stage(&mut self, stage: u8, pos_x: f32, pos_y: f32) {
        self.stage = stage.clamp(1, FINAL_STAGE);
        self.level = world::level(self.stage);
        self.player_pos = if self.hits_wall(pos_x, pos_y) {
            self.level.spawn
        } else {
            Vec2::new(pos_x, pos_y)
        };
        self.player_vel = Vec2::new(0.0, 0.0);
        self.facing = if self.stage == 1 {
            Vec2::new(1.0, 0.0)
        } else {
            Vec2::new(-1.0, 0.0)
        };
        self.trainer_pos = self.level.patrols.map(|(start, _)| start);
        self.trainer_dir = self
            .level
            .patrols
            .map(|(start, end)| end.sub(start).normalize());
        self.trainer_to_p2 = [true, true];
        self.trainer_seen = [false, false];
        self.spotted = false;
        self.capsule = None;
        self.throw_requested = false;
        self.render();
    }

    pub fn set_input(&mut self, mask: u8) {
        self.input_mask = mask;
    }

    pub fn get_buffer_ptr(&self) -> *const u8 {
        self.buffer.as_ptr()
    }

    pub fn is_spotted(&self) -> bool {
        self.spotted
    }

    pub fn set_spotted_count(&mut self, count: u32) {
        self.spotted_count = count;
    }

    pub fn get_spotted_count(&self) -> u32 {
        self.spotted_count
    }

    /// Menyimpan pilihan frontend; renderer vektor anggota 3 membaca flag ini.
    pub fn set_show_vectors(&mut self, show: bool) {
        self.show_vectors = show;
        self.render();
    }

    pub fn get_stage(&self) -> u8 {
        self.stage
    }

    pub fn throw_capsule(&mut self) {
        self.throw_requested = true;
    }

    pub fn get_pos_x(&self) -> f32 {
        self.player_pos.x
    }

    pub fn get_pos_y(&self) -> f32 {
        self.player_pos.y
    }

    pub fn update(&mut self) {
        if self.stage == FINAL_STAGE {
            return;
        }
        let mut input = Vec2::new(0.0, 0.0);
        if self.input_mask & BTN_UP != 0 {
            input.y -= 1.0;
        }
        if self.input_mask & BTN_DOWN != 0 {
            input.y += 1.0;
        }
        if self.input_mask & BTN_LEFT != 0 {
            input.x -= 1.0;
        }
        if self.input_mask & BTN_RIGHT != 0 {
            input.x += 1.0;
        }

        let tile = world::tile_at(self.player_pos.x + 8.0, self.player_pos.y + 8.0);
        self.update_player_velocity(input, tile);
        self.move_player();
        self.update_trainers();
        self.goal_reached |= world::is_goal(self.player_pos.x + 8.0, self.player_pos.y + 8.0);
        self.render();
    }

    fn update_player_velocity(&mut self, input: Vec2, tile: u8) {
        if tile == WIND_ZONE {
            // Anggota 2 menangani input, gaya, dan batas laju di fungsi ini.
            self.player_vel = wind::update_wind_velocity(self.player_vel, input);
        } else if tile == ICE {
        if input.x != 0.0 || input.y != 0.0 {
            self.facing = input.normalize();
        }

        let center = self.player_pos.add(CENTER);
        let tile = world::tile_at(self.level.map, center.x, center.y);
        if tile == ICE {
            if input.norm() > 0.0 {
                let target = input.normalize().scale(1.6);
                self.player_vel = self.player_vel.add(target.sub(self.player_vel).scale(0.1));
            }
        } else if tile == WIND_ZONE {
            self.player_vel = wind::update_wind_velocity(self.player_vel, input);
        } else {
            self.player_vel = input.normalize().scale(1.5);
        }
    }

    fn move_player(&mut self) {
        let mut next = self.player_pos.add(self.player_vel);
        if self.hits_wall(next.x, self.player_pos.y) {
            self.player_vel = self.player_vel.slide_along_wall(Vec2::new(1.0, 0.0));
            next.x = self.player_pos.x;
        }
        if self.hits_wall(next.x, next.y) {
            self.player_vel = self.player_vel.slide_along_wall(Vec2::new(0.0, 1.0));
            next.y = self.player_pos.y;
        }
        self.player_pos = next;
    }

    fn update_trainers(&mut self) {
        for (index, (start, end)) in [PATROL_A, PATROL_B].into_iter().enumerate() {
        for (index, (start, end)) in self.level.patrols.into_iter().enumerate() {
            let (pos, dir, toward_end) = patrol_step(
                self.trainer_pos[index],
                start,
                end,
                self.trainer_to_p2[index],
                PATROL_SPEED,
            );
            self.trainer_pos[index] = pos;
            self.trainer_dir[index] = dir;
            self.trainer_to_p2[index] = toward_end;
        }
        self.update_detection();
    }

    fn update_detection(&mut self) {
        for (index, fov) in TRAINER_FOV.into_iter().enumerate() {
            self.trainer_seen[index] = trainer_can_see(
                self.trainer_pos[index],
                self.trainer_dir[index],
                self.player_pos,
                TRAINER_RANGE,
                fov,
            );
            let trainer = pos.add(CENTER);
            let player = self.player_pos.add(CENTER);
            self.trainer_seen[index] = trainer_can_see(trainer, dir, player, 72.0, 60.0)
                && world::clear_path(self.level.map, trainer, player);
        }
        let spotted = self.trainer_seen.iter().any(|&seen| seen);
        if spotted && !self.spotted {
            self.spotted_count = self.spotted_count.saturating_add(1);
        }
        self.spotted = spotted;
        if self.update_capsule() {
            let stage = self.stage + 1;
            let position = if stage == FINAL_STAGE {
                self.player_pos
            } else {
                world::level(stage).spawn
            };
            self.load_stage(stage, position.x, position.y);
            return;
        }
        self.render();
    }

    fn update_capsule(&mut self) -> bool {
        if std::mem::take(&mut self.throw_requested) && self.capsule.is_none() {
            self.capsule = Some(Capsule {
                position: self.player_pos.add(CENTER),
                direction: self.facing,
                remaining: CAPSULE_RANGE,
            });
        }
        let Some(mut capsule) = self.capsule.take() else {
            return false;
        };
        let distance = capsule.remaining.min(CAPSULE_SPEED);
        let next = capsule.position.add(capsule.direction.scale(distance));
        if !world::clear_path(self.level.map, capsule.position, next) {
            return false;
        }
        if self.trainer_pos.iter().any(|&pos| {
            world::segment_hits_box(
                capsule.position,
                next,
                pos.add(Vec2::new(2.0, 2.0)),
                pos.add(Vec2::new(14.0, 14.0)),
            )
        }) {
            return true;
        }
        capsule.position = next;
        capsule.remaining -= distance;
        if capsule.remaining > 0.0 {
            self.capsule = Some(capsule);
        }
        false
    }

    fn hits_wall(&self, x: f32, y: f32) -> bool {
        if !x.is_finite() || !y.is_finite() {
            return true;
        }
        let min_x = x + 2.0;
        let max_x = x + 13.9;
        let min_y = y + 2.0;
        let max_y = y + 13.9;
        [
            (min_x, min_y),
            (max_x, min_y),
            (min_x, max_y),
            (max_x, max_y),
        ]
        .into_iter()
        .any(|(px, py)| world::tile_at(self.level.map, px, py) == WALL)
    }

    fn draw_rect(&mut self, x: i32, y: i32, w: i32, h: i32, rgba: [u8; 4]) {
        for dy in 0..h {
            for dx in 0..w {
                let (px, py) = (x + dx, y + dy);
                if px >= 0 && px < WIDTH as i32 && py >= 0 && py < HEIGHT as i32 {
                    let idx = ((py as usize) * WIDTH + (px as usize)) * 4;
                    self.buffer[idx..idx + 4].copy_from_slice(&rgba);
                }
            }
        }
    }

    fn render(&mut self) {
        for (ty, row) in self.level.map.iter().enumerate() {
            for (tx, &tile) in row.iter().enumerate() {
                let color = match tile {
                    WALL => [45, 90, 55, 255],
                    ICE => [165, 225, 250, 255],
                    _ if (tx, ty) == GOAL => [255, 209, 86, 255],
                    WIND_ZONE => [225, 205, 125, 255],
                    WIND_ZONE => [108, 168, 240, 255],
                    _ => [130, 200, 100, 255],
                };
                let size = TILE_SIZE as i32;
                let (x, y) = (tx as i32 * size, ty as i32 * size);
                self.draw_rect(x, y, size, size, color);
                if tile == WIND_ZONE {
                    let streak = [225, 245, 255, 255];
                    self.draw_rect(x + 3, y + 7, 9, 2, streak);
                    self.draw_rect(x + 9, y + 5, 2, 6, streak);
                }
            }
        }
        for (index, color) in [[40, 80, 220, 255], [125, 52, 171, 255]]
            .into_iter()
            .enumerate()
        {
            if self.stage == FINAL_STAGE {
                break;
            }
            let pos = self.trainer_pos[index];
            let dir = self.trainer_dir[index];
            let (tx, ty) = (pos.x as i32, pos.y as i32);
            self.draw_rect(tx + 2, ty + 2, 12, 12, color);
            let face_x = tx + 7 + (dir.x * 4.0) as i32;
            let face_y = ty + 7 + (dir.y * 4.0) as i32;
            self.draw_rect(face_x, face_y, 2, 2, [255, 235, 120, 255]);

            if self.trainer_seen[index] {
                self.draw_rect(tx + 6, ty - 12, 4, 8, [255, 50, 50, 255]);
                self.draw_rect(tx + 6, ty - 2, 4, 2, [255, 50, 50, 255]);
            }
        }
        self.draw_rect(
            self.player_pos.x as i32 + 2,
            self.player_pos.y as i32 + 2,
            12,
            12,
            [225, 55, 55, 255],
        );
        // Sambungkan vector_render milik anggota 3 di sini ketika tersedia:
        // baca show_vectors, player_vel, trainer_pos/dir, dan wind::WIND.
        let marker = self.player_pos.add(CENTER).add(self.facing.scale(4.0));
        self.draw_rect(
            marker.x as i32 - 1,
            marker.y as i32 - 1,
            2,
            2,
            [255, 255, 255, 255],
        );
        if let Some(capsule) = &self.capsule {
            let (x, y) = (capsule.position.x as i32, capsule.position.y as i32);
            self.draw_rect(x - 2, y - 2, 5, 5, [45, 44, 83, 255]);
            self.draw_rect(x - 1, y - 1, 3, 3, [255, 221, 100, 255]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn move_with(engine: &mut GameEngine, input: u8, frames: usize) {
        engine.set_input(input);
        for _ in 0..frames {
            engine.update();
            assert!(!engine.hits_wall(engine.player_pos.x, engine.player_pos.y));
            for pos in engine.trainer_pos {
                assert!(!engine.hits_wall(pos.x, pos.y));
            }
        }
    }

    #[test]
    fn wall_blocks_sight_and_capsules() {
        let mut engine = GameEngine::new(64.0, 64.0);
        engine.trainer_pos[0] = world::PATROL_A.1;
        engine.trainer_to_p2[0] = false;
        move_with(&mut engine, 0, 27);
        assert!(trainer_can_see(
            engine.trainer_pos[0],
            engine.trainer_dir[0],
            engine.player_pos,
            72.0,
            60.0
        ));
        assert!(!engine.is_spotted());
        engine.throw_capsule();
        move_with(&mut engine, 0, 14);
        assert!(engine.capsule.is_none());
        assert_eq!(engine.get_stage(), 1);
    }

    #[test]
    fn cross_ice_and_headwind_then_capture_in_both_levels() {
        let mut engine = GameEngine::new(world::SPAWN.x, world::SPAWN.y);
        move_with(&mut engine, BTN_UP, 43);
        move_with(&mut engine, BTN_RIGHT, 58);
        move_with(&mut engine, BTN_DOWN, 14);
        assert_eq!(engine.get_stage(), 1);
        engine.throw_capsule();
        move_with(&mut engine, BTN_LEFT, 8);
        assert_eq!(engine.get_stage(), 2);
        assert!((engine.get_pos_x() - 192.0).abs() <= 12.0);

        let mut frames = 0;
        while engine.get_pos_x() >= 53.0 && frames < 250 {
            move_with(&mut engine, BTN_LEFT, 1);
            frames += 1;
        }
        assert!(engine.get_pos_x() < 53.0);
        for _ in 0..192 {
            if engine.trainer_pos[1].y <= 84.0 {
                break;
            }
            move_with(&mut engine, 0, 1);
        }
        assert_eq!(engine.get_stage(), 2);
        engine.throw_capsule();
        move_with(&mut engine, 0, 13);
        assert_eq!(engine.get_stage(), FINAL_STAGE);
    }

    #[test]
    fn saved_position_is_checked_against_active_level() {
        let mut engine = GameEngine::new(96.0, 112.0);
        assert_eq!(
            (engine.get_pos_x(), engine.get_pos_y()),
            (world::SPAWN.x, world::SPAWN.y)
        );
        engine.load_stage(2, 112.0, 64.0);
        assert_eq!((engine.get_pos_x(), engine.get_pos_y()), (192.0, 80.0));
    }
}
