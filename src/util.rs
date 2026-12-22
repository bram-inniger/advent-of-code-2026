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

pub const fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b > 0 {
        (a, b) = (b, a % b);
    }

    a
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
