use crate::util::union_find::UnionFind;
use crate::util::{Coordinate, DIRECTIONS, Direction};
use itertools::Itertools;
use rustc_hash::FxHashMap;
use std::fmt;

pub fn solve_1(board: &str) -> u64 {
    let mut board = Board::from(board);
    board.deduce_traces(false);
    board.microseconds()
}

pub fn solve_2(board: &str) -> u64 {
    let mut board = Board::from(board);
    board.deduce_traces(true);
    board.microseconds()
}

#[derive(Debug, Clone)]
struct Board {
    tiles: FxHashMap<Coordinate, Tile>,
    width: i32,
    height: i32,
}

impl Board {
    fn deduce_traces(&mut self, single_loop: bool) {
        let coords = self.tiles.keys().copied().collect_vec();
        let mut uf = TraceUnionFind::new(self);
        for (coord, tile) in &self.tiles {
            uf.connect_neighbours(*coord, *tile);
        }

        let mut done = false;
        while !done {
            done = true;

            for &coord in &coords {
                if self.tiles[&coord] != Tile::Damaged {
                    continue;
                }

                if let Some(tile) = self.deduce_single_trace(coord, single_loop, &mut uf) {
                    done = false;
                    self.tiles.insert(coord, tile);
                    uf.connect_neighbours(coord, tile);
                }
            }
        }
    }

    fn deduce_single_trace(
        &self,
        coord: Coordinate,
        single_loop: bool,
        uf: &mut TraceUnionFind,
    ) -> Option<Tile> {
        let connectivity = |towards: Direction| {
            let tile = *self
                .tiles
                .get(&coord.neighbour(towards))
                .unwrap_or(&Tile::OutOfBounds);

            (
                tile.connects_to(towards.opposite()),
                tile.cannot_connect_to(towards.opposite()),
            )
        };

        let (connects_above, cannot_connect_above) = connectivity(Direction::Above);
        let (connects_below, cannot_connect_below) = connectivity(Direction::Below);
        let (connects_left, cannot_connect_left) = connectivity(Direction::Left);
        let (connects_right, cannot_connect_right) = connectivity(Direction::Right);

        let joined_above = single_loop && uf.is_joined(coord, Direction::Above, &self.tiles);
        let joined_below = single_loop && uf.is_joined(coord, Direction::Below, &self.tiles);
        let joined_left = single_loop && uf.is_joined(coord, Direction::Left, &self.tiles);
        let joined_right = single_loop && uf.is_joined(coord, Direction::Right, &self.tiles);

        let excluded_above = cannot_connect_above || joined_above;
        let excluded_below = cannot_connect_below || joined_below;
        let excluded_left = cannot_connect_left || joined_left;
        let excluded_right = cannot_connect_right || joined_right;

        let is_vertical = (connects_above && connects_below)
            || (!cannot_connect_above && !cannot_connect_below && excluded_left && excluded_right);
        let is_horizontal = (connects_left && connects_right)
            || (!cannot_connect_left && !cannot_connect_right && excluded_above && excluded_below);
        let is_corner_below_right = (connects_below && connects_right)
            || (!cannot_connect_below && !cannot_connect_right && excluded_above && excluded_left);
        let is_corner_below_left = (connects_below && connects_left)
            || (!cannot_connect_below && !cannot_connect_left && excluded_above && excluded_right);
        let is_corner_above_right = (connects_above && connects_right)
            || (!cannot_connect_above && !cannot_connect_right && excluded_below && excluded_left);
        let is_corner_above_left = (connects_above && connects_left)
            || (!cannot_connect_above && !cannot_connect_left && excluded_below && excluded_right);

        let candidates = [
            (is_vertical, Tile::Vertical),
            (is_horizontal, Tile::Horizontal),
            (is_corner_below_right, Tile::CornerBelowRight),
            (is_corner_below_left, Tile::CornerBelowLeft),
            (is_corner_above_right, Tile::CornerAboveRight),
            (is_corner_above_left, Tile::CornerAboveLeft),
        ]
        .iter()
        .filter(|&&(is_trace, _)| is_trace)
        .map(|&(_, tile)| tile)
        .collect_vec();

        if let [single_found] = candidates[..] {
            Some(single_found)
        } else {
            None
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

    //noinspection DuplicatedCode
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

struct TraceUnionFind {
    uf: UnionFind,
    indices: FxHashMap<Coordinate, usize>,
}

impl TraceUnionFind {
    fn new(board: &Board) -> Self {
        let uf = UnionFind::new(board.tiles.len());
        let indices = board
            .tiles
            .keys()
            .enumerate()
            .map(|(idx, &coord)| (coord, idx))
            .collect();

        Self { uf, indices }
    }

    fn connect_neighbours(&mut self, coord: Coordinate, tile: Tile) {
        for direction in DIRECTIONS {
            let neighbour = coord.neighbour(direction);
            if tile.connects_to(direction)
                && let Some(&neighbour_idx) = self.indices.get(&neighbour)
            {
                self.uf.union(self.indices[&coord], neighbour_idx);
            }
        }
    }

    fn is_joined(
        &mut self,
        coord: Coordinate,
        direction: Direction,
        tiles: &FxHashMap<Coordinate, Tile>,
    ) -> bool {
        let neighbour = coord.neighbour(direction);

        tiles.get(&neighbour) == Some(&Tile::Damaged)
            && self.uf.find(self.indices[&neighbour]) == self.uf.find(self.indices[&coord])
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

    #[test]
    fn day_09_part_02_sample() {
        let sample_1 = indoc! {"
            ...#..
            ......
            F...F.
            L..7..
            ......
            ...#..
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

        assert_eq!(662_985, solve_2(sample_1));
        assert_eq!(2_663_193, solve_2(sample_2));
    }

    #[test]
    fn day_09_part_02_solution() {
        let input = include_str!("../../inputs/day_09.txt").trim();

        assert_eq!(8_701_865_606, solve_2(input));
    }
}
