mod linalg;
mod patrol;
mod wind;
mod world;

#[cfg(test)]
mod regression_tests;

use crate::patrol::{patrol_step, PATROL_SPEED};
use crate::world::{COLS, GOAL, ICE, MAP, PATROL_A, PATROL_B, ROWS, SPAWN, TILE_SIZE, WALL};
use linalg::{trainer_can_see, Vec2};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

const WIDTH: usize = COLS * TILE_SIZE;
const HEIGHT: usize = ROWS * TILE_SIZE;
const BTN_UP: u8 = 1 << 0;
const BTN_DOWN: u8 = 1 << 1;
const BTN_LEFT: u8 = 1 << 2;
const BTN_RIGHT: u8 = 1 << 3;
const WIND_ZONE: u8 = 3;
const TRAINER_RANGE: f32 = 72.0;
const TRAINER_FOV: [f32; 2] = [60.0, 90.0];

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
    goal_reached: bool,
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
            trainer_pos: [PATROL_A.0, PATROL_B.0],
            trainer_dir: [
                PATROL_A.1.sub(PATROL_A.0).normalize(),
                PATROL_B.1.sub(PATROL_B.0).normalize(),
            ],
            trainer_to_p2: [true, true],
            trainer_seen: [false, false],
            spotted: false,
            spotted_count: 0,
            show_vectors: true,
            goal_reached: false,
            input_mask: 0,
        };
        // Older saves can overlap walls after a map layout change.
        if engine.hits_wall(pos_x, pos_y) {
            engine.player_pos = SPAWN;
        }
        engine.goal_reached = world::is_goal(engine.player_pos.x + 8.0, engine.player_pos.y + 8.0);
        engine.render();
        engine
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

    pub fn has_reached_goal(&self) -> bool {
        self.goal_reached
    }

    pub fn get_pos_x(&self) -> f32 {
        self.player_pos.x
    }

    pub fn get_pos_y(&self) -> f32 {
        self.player_pos.y
    }

    pub fn update(&mut self) {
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
            if input.norm() > 0.0 {
                let target = input.normalize().scale(1.6);
                self.player_vel = self.player_vel.add(target.sub(self.player_vel).scale(0.1));
            }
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
        }
        let spotted = self.trainer_seen.iter().any(|&seen| seen);
        if spotted && !self.spotted {
            self.spotted_count = self.spotted_count.saturating_add(1);
        }
        self.spotted = spotted;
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
        .any(|(px, py)| world::tile_at(px, py) == WALL)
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
        for (ty, row) in MAP.iter().enumerate() {
            for (tx, &tile) in row.iter().enumerate() {
                let color = match tile {
                    WALL => [45, 90, 55, 255],
                    ICE => [165, 225, 250, 255],
                    _ if (tx, ty) == GOAL => [255, 209, 86, 255],
                    WIND_ZONE => [225, 205, 125, 255],
                    _ => [130, 200, 100, 255],
                };
                let size = TILE_SIZE as i32;
                self.draw_rect(tx as i32 * size, ty as i32 * size, size, size, color);
            }
        }
        for (index, color) in [[40, 80, 220, 255], [125, 52, 171, 255]]
            .into_iter()
            .enumerate()
        {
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
    }
}

#[cfg(test)]
mod map_tests {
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
    fn spawn_to_goal_through_ice_and_around_obstacle() {
        let mut engine = GameEngine::new(SPAWN.x, SPAWN.y);
        move_with(&mut engine, 0, 1);
        assert!(!engine.is_spotted());
        move_with(&mut engine, BTN_UP, 43);
        move_with(&mut engine, BTN_RIGHT, 58);
        assert!(engine.player_pos.x < 132.0);
        assert_eq!(
            world::tile_at(engine.player_pos.x + 8.0, engine.player_pos.y + 8.0),
            ICE
        );
        move_with(&mut engine, BTN_DOWN, 14);
        move_with(&mut engine, BTN_RIGHT, 65);
        assert!(
            engine.has_reached_goal(),
            "{:?}",
            (engine.player_pos.x, engine.player_pos.y)
        );
    }

    #[test]
    fn old_save_inside_wall_returns_to_spawn() {
        let engine = GameEngine::new(96.0, 112.0);
        assert_eq!((engine.get_pos_x(), engine.get_pos_y()), (SPAWN.x, SPAWN.y));
    }
}
