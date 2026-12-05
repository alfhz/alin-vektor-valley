use crate::linalg::Vec2;

pub const TILE_SIZE: usize = 16;
pub const COLS: usize = 15;
pub const ROWS: usize = 10;
pub const GRASS: u8 = 0;
pub const WALL: u8 = 1;
pub const ICE: u8 = 2;
pub const WIND_ZONE: u8 = 3;
pub const GOAL: (usize, usize) = (13, 4);
pub const SPAWN: Vec2 = Vec2 { x: 32.0, y: 112.0 };

// Endpoints are top-left sprite coordinates in pixels.
pub const PATROL_A: (Vec2, Vec2) = (Vec2 { x: 112.0, y: 64.0 }, Vec2 { x: 144.0, y: 64.0 });
pub const PATROL_B: (Vec2, Vec2) = (Vec2 { x: 176.0, y: 32.0 }, Vec2 { x: 176.0, y: 112.0 });

const MAP_ONE: [[u8; COLS]; ROWS] = [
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
        WALL, GRASS, GRASS, GRASS, GRASS, GRASS, WALL, ICE, ICE, ICE, GRASS, WIND_ZONE, WIND_ZONE,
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

pub fn is_goal(px: f32, py: f32) -> bool {
    tile_index(px, py) == Some(GOAL)
}

type Map = [[u8; COLS]; ROWS];

pub struct Level {
    pub map: &'static Map,
    pub spawn: Vec2,
    pub patrols: [(Vec2, Vec2); 2],
}

const MAP_TWO: Map = [
    [
        WALL, WALL, WALL, WALL, WALL, WALL, WALL, WALL, WALL, WALL, WALL, WALL, WALL, WALL, WALL,
    ],
    [
        WALL, GRASS, GRASS, GRASS, GRASS, GRASS, GRASS, WALL, GRASS, GRASS, GRASS, GRASS, GRASS,
        GRASS, WALL,
    ],
    [
        WALL, GRASS, ICE, ICE, ICE, GRASS, GRASS, WALL, GRASS, GRASS, GRASS, GRASS, GRASS, GRASS,
        WALL,
    ],
    [
        WALL, GRASS, ICE, ICE, ICE, GRASS, GRASS, WALL, GRASS, GRASS, WALL, GRASS, GRASS, GRASS,
        WALL,
    ],
    [
        WALL, GRASS, GRASS, GRASS, GRASS, GRASS, GRASS, WALL, GRASS, GRASS, WALL, GRASS, GRASS,
        GRASS, WALL,
    ],
    [
        WALL, GRASS, GRASS, GRASS, WIND_ZONE, WIND_ZONE, WIND_ZONE, WIND_ZONE, WIND_ZONE,
        WIND_ZONE, WIND_ZONE, WIND_ZONE, GRASS, GRASS, WALL,
    ],
    [
        WALL, GRASS, GRASS, GRASS, GRASS, GRASS, GRASS, WALL, GRASS, GRASS, WALL, GRASS, GRASS,
        GRASS, WALL,
    ],
    [
        WALL, GRASS, GRASS, GRASS, GRASS, GRASS, GRASS, WALL, GRASS, GRASS, WALL, GRASS, GRASS,
        GRASS, WALL,
    ],
    [
        WALL, GRASS, GRASS, GRASS, GRASS, GRASS, GRASS, WALL, GRASS, GRASS, GRASS, GRASS, GRASS,
        GRASS, WALL,
    ],
    [
        WALL, WALL, WALL, WALL, WALL, WALL, WALL, WALL, WALL, WALL, WALL, WALL, WALL, WALL, WALL,
    ],
];

pub fn level(stage: u8) -> Level {
    if stage >= 2 {
        Level {
            map: &MAP_TWO,
            spawn: Vec2::new(192.0, 80.0),
            patrols: [
                (Vec2::new(32.0, 64.0), Vec2::new(64.0, 64.0)),
                (Vec2::new(32.0, 80.0), Vec2::new(32.0, 128.0)),
            ],
        }
    } else {
        Level {
            map: &MAP_ONE,
            spawn: SPAWN,
            patrols: [PATROL_A, PATROL_B],
        }
    }
}

pub fn tile_at(map: &Map, px: f32, py: f32) -> u8 {
    tile_index(px, py).map_or(WALL, |(x, y)| map[y][x])
}

pub fn segment_hits_box(start: Vec2, end: Vec2, min: Vec2, max: Vec2) -> bool {
    let mut enter = 0.0_f32;
    let mut exit = 1.0_f32;
    for (a, b, low, high) in [
        (start.x, end.x, min.x, max.x),
        (start.y, end.y, min.y, max.y),
    ] {
        let travel = b - a;
        if travel == 0.0 {
            if a < low || a > high {
                return false;
            }
        } else {
            let near = (low - a) / travel;
            let far = (high - a) / travel;
            enter = enter.max(near.min(far));
            exit = exit.min(near.max(far));
        }
    }
    enter <= exit
}

// Check every wall in the segment's bounding region, including corner grazes.
pub fn clear_path(map: &Map, start: Vec2, end: Vec2) -> bool {
    let (Some((sx, sy)), Some((ex, ey))) = (tile_index(start.x, start.y), tile_index(end.x, end.y))
    else {
        return false;
    };
    for (y, row) in map
        .iter()
        .enumerate()
        .take(sy.max(ey) + 1)
        .skip(sy.min(ey).saturating_sub(1))
    {
        for (x, &tile) in row
            .iter()
            .enumerate()
            .take(sx.max(ex) + 1)
            .skip(sx.min(ex).saturating_sub(1))
        {
            if tile == WALL {
                let min = Vec2::new((x * TILE_SIZE) as f32, (y * TILE_SIZE) as f32);
                let max = min.add(Vec2::new(TILE_SIZE as f32, TILE_SIZE as f32));
                if segment_hits_box(start, end, min, max) {
                    return false;
                }
            }
        }
    }
    true
}
