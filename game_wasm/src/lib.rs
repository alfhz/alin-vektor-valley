mod linalg;
mod patrol;
mod wind;
mod world;

#[cfg(test)]
mod regression_tests;

use crate::patrol::{patrol_step, PATROL_SPEED};
use crate::world::{Level, COLS, GOAL, ICE, ROWS, TILE_SIZE, WALL, WIND_ZONE};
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
const TRAINER_RANGE: f32 = 72.0;
const TRAINER_FOV: [f32; 2] = [60.0, 90.0];

// Kenney Tiny Dungeon (CC0), 16 x 16 RGBA pixels in row-major order.
const SPRITE_BYTES: usize = TILE_SIZE * TILE_SIZE * 4;
const PLAYER_SPRITE: &[u8; SPRITE_BYTES] =
    include_bytes!("../assets/kenney-tiny-dungeon/player.rgba");
const TRAINER_SPRITES: [&[u8; SPRITE_BYTES]; 2] = [
    include_bytes!("../assets/kenney-tiny-dungeon/trainer-a.rgba"),
    include_bytes!("../assets/kenney-tiny-dungeon/trainer-b.rgba"),
];
const SIGHT_COLORS: [[u8; 3]; 2] = [[255, 198, 62], [221, 111, 247]];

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
    goal_reached: bool,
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
        let center = self.player_pos.add(CENTER);
        self.goal_reached = self.stage == 1 && world::is_goal(center.x, center.y);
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

    /// Menampilkan atau menyembunyikan area pandang Trainer.
    pub fn set_show_vectors(&mut self, show: bool) {
        self.show_vectors = show;
        self.render();
    }

    pub fn has_reached_goal(&self) -> bool {
        self.goal_reached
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

        let center = self.player_pos.add(CENTER);
        let tile = world::tile_at(self.level.map, center.x, center.y);
        self.update_player_velocity(input, tile);
        self.move_player();
        self.update_trainers();
        let center = self.player_pos.add(CENTER);
        self.goal_reached |= self.stage == 1 && world::is_goal(center.x, center.y);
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

    fn update_player_velocity(&mut self, input: Vec2, tile: u8) {
        if input.x != 0.0 || input.y != 0.0 {
            self.facing = input.normalize();
        }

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

    fn trainer_sees_point(&self, index: usize, point: Vec2) -> bool {
        let origin = self.trainer_pos[index].add(CENTER);
        trainer_can_see(
            origin,
            self.trainer_dir[index],
            point,
            TRAINER_RANGE,
            TRAINER_FOV[index],
        ) && world::clear_path(self.level.map, origin, point)
    }

    fn update_detection(&mut self) {
        let player = self.player_pos.add(CENTER);
        for index in 0..self.trainer_seen.len() {
            self.trainer_seen[index] = self.trainer_sees_point(index, player);
        }
        let spotted = self.trainer_seen.iter().any(|&seen| seen);
        if spotted && !self.spotted {
            self.spotted_count = self.spotted_count.saturating_add(1);
        }
        self.spotted = spotted;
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

    fn draw_sprite(&mut self, pos: Vec2, sprite: &[u8; SPRITE_BYTES]) {
        for (index, pixel) in sprite.chunks_exact(4).enumerate() {
            if pixel[3] != 0 {
                let x = pos.x as i32 + (index % TILE_SIZE) as i32;
                let y = pos.y as i32 + (index / TILE_SIZE) as i32;
                self.draw_rect(x, y, 1, 1, [pixel[0], pixel[1], pixel[2], pixel[3]]);
            }
        }
    }

    fn draw_trainer_sight(&mut self, index: usize, color: [u8; 3]) {
        let origin = self.trainer_pos[index].add(CENTER);
        let min_x = ((origin.x - TRAINER_RANGE).floor() as usize).min(WIDTH);
        let max_x = ((origin.x + TRAINER_RANGE).ceil() as usize).min(WIDTH);
        let min_y = ((origin.y - TRAINER_RANGE).floor() as usize).min(HEIGHT);
        let max_y = ((origin.y + TRAINER_RANGE).ceil() as usize).min(HEIGHT);
        for y in min_y..max_y {
            for x in min_x..max_x {
                let point = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                if self.trainer_sees_point(index, point) {
                    let offset = (y * WIDTH + x) * 4;
                    for (channel, tint) in self.buffer[offset..offset + 3].iter_mut().zip(color) {
                        *channel = ((u16::from(*channel) * 2 + u16::from(tint)) / 3) as u8;
                    }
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
                    _ if self.stage == 1 && (tx, ty) == GOAL => [255, 209, 86, 255],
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
        if self.show_vectors && self.stage != FINAL_STAGE {
            for (index, color) in SIGHT_COLORS.into_iter().enumerate() {
                self.draw_trainer_sight(index, color);
            }
        }
        for (index, sprite) in TRAINER_SPRITES.into_iter().enumerate() {
            if self.stage == FINAL_STAGE {
                break;
            }
            let pos = self.trainer_pos[index];
            let dir = self.trainer_dir[index];
            let (tx, ty) = (pos.x as i32, pos.y as i32);
            self.draw_sprite(pos, sprite);
            let face_x = tx + 7 + (dir.x * 4.0) as i32;
            let face_y = ty + 7 + (dir.y * 4.0) as i32;
            self.draw_rect(face_x, face_y, 2, 2, [255, 235, 120, 255]);

            if self.trainer_seen[index] {
                self.draw_rect(tx + 6, ty - 12, 4, 8, [255, 50, 50, 255]);
                self.draw_rect(tx + 6, ty - 2, 4, 2, [255, 50, 50, 255]);
            }
        }
        self.draw_sprite(self.player_pos, PLAYER_SPRITE);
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
    fn trainer_sight_overlay_respects_walls_and_range() {
        let mut engine = GameEngine::new(world::SPAWN.x, world::SPAWN.y);
        engine.trainer_pos[0] = Vec2::new(128.0, 64.0);
        engine.trainer_dir = [Vec2::new(-1.0, 0.0), Vec2::new(0.0, 0.0)];

        engine.set_show_vectors(false);
        let terrain = engine.buffer.clone();
        engine.set_show_vectors(true);

        let pixel = |x: usize, y: usize| (y * WIDTH + x) * 4;
        let visible = pixel(120, 72);
        assert_ne!(
            engine.buffer[visible..visible + 4],
            terrain[visible..visible + 4]
        );
        for (x, y) in [(100, 72), (88, 72), (56, 72), (120, 50), (153, 72)] {
            let offset = pixel(x, y);
            assert_eq!(
                engine.buffer[offset..offset + 4],
                terrain[offset..offset + 4]
            );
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
