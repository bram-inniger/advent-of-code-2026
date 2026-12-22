use crate::util::a_star::{Graphable, a_star};
use crate::util::{Coordinate, DIRECTIONS};
use itertools::Itertools;
use rustc_hash::FxHashMap;
use std::collections::VecDeque;

pub fn solve_1(regions: &str) -> u64 {
    solve(regions, |region| region.fewest_instructions())
}

pub fn solve_2(regions: &str) -> u64 {
    solve(regions, |region| region.fewest_instructions_broadcast())
}

fn solve(regions: &str, scoring: fn(Region) -> u64) -> u64 {
    regions
        .split("\n\n")
        .map(Region::from)
        .map(scoring)
        .product()
}

#[derive(Debug, Clone)]
struct Region {
    robots: Vec<Coordinate>,
    shelters: Vec<Coordinate>,
    tiles: FxHashMap<Coordinate, Tile>,
}

impl Region {
    fn fewest_instructions(&self) -> u64 {
        let distances = self.distances_from(&self.robots);

        self.shelters
            .iter()
            .map(|shelter| u64::from(distances[shelter]))
            .sum()
    }

    fn fewest_instructions_broadcast(&self) -> u64 {
        let sorted_robots = self
            .robots
            .iter()
            .copied()
            .sorted_by_key(|robot| robot.x)
            .collect();
        let sorted_shelters = self
            .shelters
            .iter()
            .copied()
            .sorted_by_key(|shelter| shelter.x)
            .collect_vec();

        let context = BroadcastContext {
            tiles: &self.tiles,
            precomputed_distances: self.distances_from(&sorted_shelters),
        };

        a_star(sorted_robots, &sorted_shelters, &context)
            .map(|(_, instructions)| instructions)
            .expect("the robots to reach their shelters")
    }

    fn distances_from(&self, sources: &[Coordinate]) -> FxHashMap<Coordinate, u32> {
        let mut visited = FxHashMap::<Coordinate, u32>::default();
        let mut to_visit = VecDeque::<(Coordinate, u32)>::default();

        for &source in sources {
            to_visit.push_back((source, 0));
        }

        while let Some((coordinate, distance)) = to_visit.pop_front() {
            if visited.contains_key(&coordinate) {
                continue;
            }
            visited.insert(coordinate, distance);

            let neighbours = coordinate
                .neighbours()
                .into_values()
                .filter(|neighbour| self.tiles[neighbour].is_visitable());

            for neighbour in neighbours {
                to_visit.push_back((neighbour, distance + 1));
            }
        }

        visited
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
            .map(|(&coordinate, _)| coordinate)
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

#[derive(Debug)]
pub struct BroadcastContext<'a> {
    tiles: &'a FxHashMap<Coordinate, Tile>,
    precomputed_distances: FxHashMap<Coordinate, u32>,
}

impl Graphable for Vec<Coordinate> {
    type Context<'a> = BroadcastContext<'a>;

    fn neighbors(&self, context: &Self::Context<'_>) -> Vec<(Self, u64)> {
        DIRECTIONS
            .into_iter()
            .map(|direction| {
                let robots = self
                    .iter()
                    .map(|&robot| {
                        let neighbour = robot.neighbour(direction);

                        if context.tiles[&neighbour].is_visitable() {
                            neighbour
                        } else {
                            robot
                        }
                    })
                    .collect_vec();

                (robots, 1)
            })
            .collect()
    }

    fn heuristic(&self, _: &Self, context: &Self::Context<'_>) -> u64 {
        self.iter()
            .map(|robot| u64::from(context.precomputed_distances[robot]))
            .max()
            .unwrap_or_default()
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

    #[test]
    fn day_10_part_02_sample() {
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

        assert_eq!(21 * 16 * 34, solve_2(sample));
    }

    #[test]
    fn day_10_part_02_solution() {
        let input = include_str!("../../inputs/day_10.txt").trim();

        assert_eq!(974_610_000, solve_2(input));
    }
}
