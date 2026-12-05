use crate::linalg::Vec2;

pub const TILE_SIZE: usize = 16;
pub const COLS: usize = 15;
pub const ROWS: usize = 10;
pub const GRASS: u8 = 0;
pub const WALL: u8 = 1;
pub const ICE: u8 = 2;
pub const SPAWN: Vec2 = Vec2 { x: 32.0, y: 112.0 };
pub const GOAL: (usize, usize) = (13, 4);

// Endpoints are top-left sprite coordinates in pixels.
pub const PATROL_A: (Vec2, Vec2) = (Vec2 { x: 112.0, y: 64.0 }, Vec2 { x: 144.0, y: 64.0 });
pub const PATROL_B: (Vec2, Vec2) = (Vec2 { x: 176.0, y: 32.0 }, Vec2 { x: 176.0, y: 112.0 });

pub const MAP: [[u8; COLS]; ROWS] = [
    [
        WALL, WALL, WALL, WALL, WALL, WALL, WALL, WALL, WALL, WALL, WALL, WALL, WALL, WALL, WALL,
    ],
    [
        WALL, GRASS, GRASS, GRASS, GRASS, GRASS, WALL, GRASS, GRASS, GRASS, GRASS, GRASS, GRASS,
        GRASS, WALL,
    ],
    [
        WALL, GRASS, GRASS, GRASS, GRASS, GRASS, WALL, GRASS, GRASS, WALL, GRASS, GRASS, GRASS,
        GRASS, WALL,
    ],
    [
        WALL, GRASS, GRASS, ICE, ICE, ICE, ICE, ICE, ICE, WALL, GRASS, GRASS, GRASS, GRASS, WALL,
    ],
    [
        WALL, GRASS, GRASS, GRASS, GRASS, GRASS, WALL, ICE, ICE, ICE, GRASS, GRASS, GRASS, GRASS,
        WALL,
    ],
    [
        WALL, GRASS, GRASS, GRASS, GRASS, GRASS, WALL, GRASS, GRASS, GRASS, GRASS, GRASS, GRASS,
        GRASS, WALL,
    ],
    [
        WALL, GRASS, GRASS, GRASS, GRASS, GRASS, WALL, GRASS, GRASS, GRASS, GRASS, GRASS, GRASS,
        GRASS, WALL,
    ],
    [
        WALL, GRASS, GRASS, GRASS, GRASS, GRASS, WALL, GRASS, GRASS, GRASS, GRASS, GRASS, GRASS,
        GRASS, WALL,
    ],
    [
        WALL, GRASS, GRASS, GRASS, GRASS, GRASS, WALL, GRASS, GRASS, GRASS, GRASS, GRASS, GRASS,
        GRASS, WALL,
    ],
    [
        WALL, WALL, WALL, WALL, WALL, WALL, WALL, WALL, WALL, WALL, WALL, WALL, WALL, WALL, WALL,
    ],
];

fn tile_index(px: f32, py: f32) -> Option<(usize, usize)> {
    if !(0.0..(COLS * TILE_SIZE) as f32).contains(&px)
        || !(0.0..(ROWS * TILE_SIZE) as f32).contains(&py)
    {
        return None;
    }
    Some((px as usize / TILE_SIZE, py as usize / TILE_SIZE))
}

pub fn tile_at(px: f32, py: f32) -> u8 {
    tile_index(px, py).map_or(WALL, |(x, y)| MAP[y][x])
}

pub fn is_goal(px: f32, py: f32) -> bool {
    tile_index(px, py) == Some(GOAL)
}
