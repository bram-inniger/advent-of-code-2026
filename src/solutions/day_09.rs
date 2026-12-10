use crate::util::{Coordinate, Direction};
use itertools::Itertools;
use rustc_hash::FxHashMap;
use std::fmt;

pub fn solve_1(board: &str) -> u64 {
    let mut board = Board::from(board);
    board.deduce_traces();
    board.microseconds()
}

#[derive(Debug, Clone)]
struct Board {
    tiles: FxHashMap<Coordinate, Tile>,
    width: i32,
    height: i32,
}

impl Board {
    fn deduce_traces(&mut self) {
        let coords = self.tiles.iter().map(|(&c, _)| c).collect_vec();
        let mut done = false;

        while !done {
            done = true;

            for &coord in &coords {
                let tile = self.tiles[&coord];
                if tile != Tile::Damaged {
                    continue;
                }

                let neighbours = coord
                    .neighbours()
                    .into_iter()
                    .map(|(direction, neighbour)| {
                        (
                            direction,
                            *self.tiles.get(&neighbour).unwrap_or(&Tile::OutOfBounds),
                        )
                    })
                    .collect::<FxHashMap<_, _>>();

                let is_vertical = (neighbours[&Direction::Above].connects_to(Direction::Below)
                    && neighbours[&Direction::Below].connects_to(Direction::Above))
                    || (neighbours[&Direction::Right].cannot_connect_to(Direction::Left)
                        && neighbours[&Direction::Left].cannot_connect_to(Direction::Right));
                let is_horizontal = (neighbours[&Direction::Right].connects_to(Direction::Left)
                    && neighbours[&Direction::Left].connects_to(Direction::Right))
                    || (neighbours[&Direction::Above].cannot_connect_to(Direction::Below)
                        && neighbours[&Direction::Below].cannot_connect_to(Direction::Above));
                let is_corner_above_right = (neighbours[&Direction::Above]
                    .connects_to(Direction::Below)
                    && neighbours[&Direction::Right].connects_to(Direction::Left))
                    || (neighbours[&Direction::Below].cannot_connect_to(Direction::Above)
                        && neighbours[&Direction::Left].cannot_connect_to(Direction::Right));
                let is_corner_above_left = (neighbours[&Direction::Above]
                    .connects_to(Direction::Below)
                    && neighbours[&Direction::Left].connects_to(Direction::Right))
                    || (neighbours[&Direction::Below].cannot_connect_to(Direction::Above)
                        && neighbours[&Direction::Right].cannot_connect_to(Direction::Left));
                let is_corner_below_right = (neighbours[&Direction::Below]
                    .connects_to(Direction::Above)
                    && neighbours[&Direction::Right].connects_to(Direction::Left))
                    || (neighbours[&Direction::Above].cannot_connect_to(Direction::Below)
                        && neighbours[&Direction::Left].cannot_connect_to(Direction::Right));
                let is_corner_below_left = (neighbours[&Direction::Below]
                    .connects_to(Direction::Above)
                    && neighbours[&Direction::Left].connects_to(Direction::Right))
                    || (neighbours[&Direction::Above].cannot_connect_to(Direction::Below)
                        && neighbours[&Direction::Right].cannot_connect_to(Direction::Left));

                let found_tile = if is_horizontal {
                    Tile::Horizontal
                } else if is_vertical {
                    Tile::Vertical
                } else if is_corner_above_right {
                    Tile::CornerAboveRight
                } else if is_corner_above_left {
                    Tile::CornerAboveLeft
                } else if is_corner_below_right {
                    Tile::CornerBelowRight
                } else if is_corner_below_left {
                    Tile::CornerBelowLeft
                } else {
                    Tile::Damaged
                };
                self.tiles.insert(coord, found_tile);

                if found_tile != tile {
                    done = false;
                }
            }
        }
    }

    fn microseconds(&self) -> u64 {
        self.tiles
            .iter()
            .map(|(Coordinate { x, y }, tile)| {
                let position_factor = 1 + y + 1000 * x;
                tile.base_print_time() * position_factor
            })
            .map(|cost| u64::try_from(cost).expect("a positive integer"))
            .sum()
    }
}

impl From<&str> for Board {
    //noinspection DuplicatedCode
    fn from(board: &str) -> Self {
        let lines = board.lines().collect_vec();

        let width = i32::try_from(lines[0].len()).expect("the usize to fit in i32");
        let height = i32::try_from(lines.len()).expect("the usize to fit in i32");
        let tiles = board
            .lines()
            .enumerate()
            .flat_map(|(y, line)| {
                line.chars().enumerate().map(move |(x, c)| {
                    (
                        Coordinate {
                            x: i32::try_from(x).expect("the usize to fit in i32"),
                            y: i32::try_from(y).expect("the usize to fit in i32"),
                        },
                        Tile::from(c),
                    )
                })
            })
            .collect::<FxHashMap<_, _>>();

        Self {
            tiles,
            width,
            height,
        }
    }
}

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let display = (0..self.height)
            .map(|y| {
                (0..self.width)
                    .map(|x| self.tiles[&Coordinate { x, y }].to_string())
                    .collect::<String>()
            })
            .join("\n");
        write!(f, "{display}")
    }
}

#[derive(Debug, Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Default)]
enum Tile {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    CornerBelowRight,
    CornerBelowLeft,
    CornerAboveRight,
    CornerAboveLeft,
    #[default]
    OutOfBounds,
}

impl Tile {
    fn base_print_time(self) -> i32 {
        match self {
            Self::Obstruction | Self::Damaged => 0,
            Self::Vertical => 2,
            Self::Horizontal => 3,
            Self::CornerBelowRight => 5,
            Self::CornerBelowLeft => 7,
            Self::CornerAboveRight => 11,
            Self::CornerAboveLeft => 13,
            Self::OutOfBounds => unreachable!(),
        }
    }

    const fn connects_to(self, direction: Direction) -> bool {
        match direction {
            Direction::Above => match self {
                Self::Obstruction
                | Self::Damaged
                | Self::Horizontal
                | Self::CornerBelowRight
                | Self::CornerBelowLeft
                | Self::OutOfBounds => false,
                Self::Vertical | Self::CornerAboveRight | Self::CornerAboveLeft => true,
            },
            Direction::Right => match self {
                Self::Obstruction
                | Self::Damaged
                | Self::Vertical
                | Self::CornerBelowLeft
                | Self::CornerAboveLeft
                | Self::OutOfBounds => false,
                Self::Horizontal | Self::CornerBelowRight | Self::CornerAboveRight => true,
            },
            Direction::Below => match self {
                Self::Obstruction
                | Self::Damaged
                | Self::Horizontal
                | Self::CornerAboveRight
                | Self::CornerAboveLeft
                | Self::OutOfBounds => false,
                Self::CornerBelowRight | Self::CornerBelowLeft | Self::Vertical => true,
            },
            Direction::Left => match self {
                Self::Obstruction
                | Self::Damaged
                | Self::Vertical
                | Self::CornerBelowRight
                | Self::CornerAboveRight
                | Self::OutOfBounds => false,
                Self::Horizontal | Self::CornerBelowLeft | Self::CornerAboveLeft => true,
            },
        }
    }

    const fn cannot_connect_to(self, direction: Direction) -> bool {
        match direction {
            Direction::Above => match self {
                Self::Obstruction
                | Self::Horizontal
                | Self::CornerBelowRight
                | Self::CornerBelowLeft
                | Self::OutOfBounds => true,
                Self::Vertical | Self::CornerAboveRight | Self::CornerAboveLeft | Self::Damaged => {
                    false
                }
            },
            Direction::Right => match self {
                Self::Obstruction
                | Self::Vertical
                | Self::CornerBelowLeft
                | Self::CornerAboveLeft
                | Self::OutOfBounds => true,
                Self::Horizontal
                | Self::CornerBelowRight
                | Self::CornerAboveRight
                | Self::Damaged => false,
            },
            Direction::Below => match self {
                Self::Obstruction
                | Self::Horizontal
                | Self::CornerAboveRight
                | Self::CornerAboveLeft
                | Self::OutOfBounds => true,
                Self::CornerBelowRight | Self::CornerBelowLeft | Self::Vertical | Self::Damaged => {
                    false
                }
            },
            Direction::Left => match self {
                Self::Obstruction
                | Self::Vertical
                | Self::CornerBelowRight
                | Self::CornerAboveRight
                | Self::OutOfBounds => true,
                Self::Horizontal
                | Self::CornerBelowLeft
                | Self::CornerAboveLeft
                | Self::Damaged => false,
            },
        }
    }
}

impl From<char> for Tile {
    fn from(tile: char) -> Self {
        match tile {
            '#' => Self::Obstruction,
            '.' => Self::Damaged,
            '|' => Self::Vertical,
            '-' => Self::Horizontal,
            'F' => Self::CornerBelowRight,
            '7' => Self::CornerBelowLeft,
            'L' => Self::CornerAboveRight,
            'J' => Self::CornerAboveLeft,
            _ => unreachable!(),
        }
    }
}

impl fmt::Display for Tile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let display = match self {
            Self::Obstruction => '#',
            Self::Damaged => '.',
            Self::Vertical => '|',
            Self::Horizontal => '-',
            Self::CornerBelowRight => 'F',
            Self::CornerBelowLeft => '7',
            Self::CornerAboveRight => 'L',
            Self::CornerAboveLeft => 'J',
            Self::OutOfBounds => unreachable!(),
        };
        write!(f, "{display}")
    }
}

#[cfg(test)]
mod tests {
    use indoc::indoc;
    use pretty_assertions::assert_eq;

    use super::*;

    #[test]
    fn day_09_part_01_sample() {
        let sample_1 = indoc! {"
            F-7
            |#|
            L-J
        "};
        let sample_2 = indoc! {"
            ..........
            .|.F..|...
            ..|....-..
            ...L.F-..J
            L...#...-.
            .....-...|
            ..7#L..|..
            |.........
            ..||..-.-.
            ..........
        "};

        assert_eq!(50_104, solve_1(sample_1));
        assert_eq!(1_853_455, solve_1(sample_2));
    }

    #[test]
    fn day_09_part_01_solution() {
        let input = include_str!("../../inputs/day_09.txt").trim();

        assert_eq!(7_906_715_229, solve_1(input));
    }
}
