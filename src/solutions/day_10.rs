use crate::util::Coordinate;
use rustc_hash::{FxHashMap, FxHashSet};
use std::collections::VecDeque;

pub fn solve_1(regions: &str) -> u64 {
    regions
        .split("\n\n")
        .map(Region::from)
        .map(|region| region.fewest_instructions())
        .product()
}

#[derive(Debug, Clone)]
struct Region {
    robots: Vec<Robot>,
    shelters: FxHashSet<Coordinate>,
    tiles: FxHashMap<Coordinate, Tile>,
}

impl Region {
    fn fewest_instructions(&self) -> u64 {
        self.robots
            .iter()
            .map(|robot| robot.fewest_instructions(self))
            .sum()
    }
}

impl From<&str> for Region {
    //noinspection DuplicatedCode
    fn from(region: &str) -> Self {
        let tiles = region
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
        let robots = tiles
            .iter()
            .filter(|&(_, &tile)| tile == Tile::Robot)
            .map(|(&coordinate, _)| Robot { coordinate })
            .collect();
        let shelters = tiles
            .iter()
            .filter(|&(_, &tile)| tile == Tile::Shelter)
            .map(|(&coord, _)| coord)
            .collect();

        Self {
            robots,
            shelters,
            tiles,
        }
    }
}

#[derive(Debug, Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash)]
struct Robot {
    coordinate: Coordinate,
}

impl Robot {
    fn fewest_instructions(self, region: &Region) -> u64 {
        let mut visited = FxHashMap::<Coordinate, u64>::default();
        let mut to_visit = VecDeque::<(Coordinate, u64)>::default();
        to_visit.push_back((self.coordinate, 0));

        while let Some((coordinate, instructions)) = to_visit.pop_front() {
            if visited.contains_key(&coordinate) {
                continue;
            }
            visited.insert(coordinate, instructions);

            let neighbours = coordinate
                .neighbours()
                .into_values()
                .filter(|neighbour| region.tiles[neighbour].is_visitable());

            for neighbour in neighbours {
                if region.shelters.contains(&neighbour) {
                    return instructions + 1;
                }

                to_visit.push_back((neighbour, instructions + 1));
            }
        }

        unreachable!()
    }
}

#[derive(Debug, Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash)]
enum Tile {
    Path,
    Crystal,
    Robot,
    Shelter,
}

impl Tile {
    const fn is_visitable(self) -> bool {
        match self {
            Self::Path | Self::Robot | Self::Shelter => true,
            Self::Crystal => false,
        }
    }
}

impl From<char> for Tile {
    fn from(tile: char) -> Self {
        match tile {
            '.' => Self::Path,
            '#' => Self::Crystal,
            '@' => Self::Robot,
            'S' => Self::Shelter,
            _ => unreachable!(),
        }
    }
}

#[cfg(test)]
mod tests {
    use indoc::indoc;
    use pretty_assertions::assert_eq;

    use super::*;

    #[test]
    fn day_10_part_01_sample() {
        let sample = indoc! {"
            ###################
            #@#...#@....#@....#
            #.#.#.#.###.#.#####
            #...#.#.#.#.#.#...#
            #.#####.#.#.#.#.#.#
            #....S#...#S#...#S#
            ###################

            #########################
            #@..#.#@....#@..#.#@....#
            #.###.#.#####.#.#.#####.#
            #.....#.#...#.#.#.#.#...#
            #####.#.#.###.###.#.#.###
            #....S#....S#....S#....S#
            #########################

            #########################
            #@..#...#@....#.#@......#
            #.#.#.#.#.#####.#.#.#####
            #.#...#.#.#.....#.#.....#
            #.#######.#.###.#.#####.#
            #...#...#.#...#.#.#...#.#
            #.#.#.###.###.#.#.###.#.#
            #.#....S#.....#S#...#..S#
            #########################
        "};

        assert_eq!(48_384, solve_1(sample));
    }

    #[test]
    fn day_10_part_01_solution() {
        let input = include_str!("../../inputs/day_10.txt").trim();

        assert_eq!(45_048_213_504, solve_1(input));
    }
}
