#![allow(dead_code)]

use rustc_hash::FxHashMap;

pub mod a_star;
pub mod circular_list;
pub mod interval;
pub mod union_find;

pub const BASE_10: u32 = 10;

pub const fn lcm(a: u64, b: u64) -> u64 {
    a / gcd(a, b) * b
}

pub const fn gcd(a: u64, b: u64) -> u64 {
    let mut pair = (a, b);

    while pair.1 > 0 {
        pair = (pair.1, pair.0 % pair.1);
    }

    pair.0
}

// Integer sqrt based on Newton's method
pub const fn isqrt(n: u64) -> u64 {
    if n == 0 {
        return 0;
    }

    let mut x = n;
    let mut y = x.div_ceil(2);

    while y < x {
        x = y;
        y = u64::midpoint(x, n / x);
    }

    x
}

#[derive(Debug, Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Default)]
pub struct Coordinate {
    pub x: i32,
    pub y: i32,
}

impl Coordinate {
    pub fn neighbours(self) -> FxHashMap<Direction, Self> {
        DIRECTIONS
            .into_iter()
            .map(|direction| (direction, self.neighbour(direction)))
            .collect()
    }

    pub const fn neighbour(self, direction: Direction) -> Self {
        match direction {
            Direction::Above => Self {
                x: self.x,
                y: self.y - 1,
            },
            Direction::Right => Self {
                x: self.x + 1,
                y: self.y,
            },
            Direction::Below => Self {
                x: self.x,
                y: self.y + 1,
            },
            Direction::Left => Self {
                x: self.x - 1,
                y: self.y,
            },
        }
    }
}

pub const DIRECTIONS: [Direction; 4] = [
    Direction::Above,
    Direction::Right,
    Direction::Below,
    Direction::Left,
];

#[derive(Debug, Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash)]
pub enum Direction {
    Above,
    Right,
    Below,
    Left,
}

impl Direction {
    pub const fn opposite(self) -> Self {
        match self {
            Self::Above => Self::Below,
            Self::Right => Self::Left,
            Self::Below => Self::Above,
            Self::Left => Self::Right,
        }
    }
}
