use crate::util::a_star::{Graphable, a_star};
use itertools::Itertools;
use regex::Regex;
use rustc_hash::{FxHashMap, FxHashSet};
use std::collections::VecDeque;
use std::sync::LazyLock;

pub fn solve_1(rooms: &str) -> u64 {
    let rooms = rooms
        .split("\n\n\n")
        .map(Room::from)
        .map(|room| (room.name, room))
        .collect::<FxHashMap<_, _>>();

    let mut distances = rooms
        .iter()
        .map(|(&name, room)| (name, room.doorway_distances()))
        .collect::<FxHashMap<_, _>>();

    for _ in 0..9 {
        distances = rooms
            .values()
            .map(|room| (room.name, room.recursive_expand(&distances)))
            .collect();
    }

    distances[&'T'][Direction::West.idx()][Direction::East.idx()].expect("a path to exist")
}

pub const fn solve_2() {
    // Deliver the supplier
}

#[derive(Debug, Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash)]
struct Coordinate {
    x: usize,
    y: usize,
}

static DIRECTIONS: [Direction; 4] = [
    Direction::North,
    Direction::East,
    Direction::South,
    Direction::West,
];

impl Coordinate {
    fn neighbour(self, direction: Direction, size: usize) -> Option<Self> {
        let neighbour = match direction {
            Direction::North => Self {
                x: self.x,
                y: self.y.checked_sub(1)?,
            },
            Direction::East => Self {
                x: self.x + 1,
                y: self.y,
            },
            Direction::South => Self {
                x: self.x,
                y: self.y + 1,
            },
            Direction::West => Self {
                x: self.x.checked_sub(1)?,
                y: self.y,
            },
        };
        (neighbour.x < size && neighbour.y < size).then_some(neighbour)
    }

    fn neighbours(self, size: usize) -> impl Iterator<Item = Self> {
        DIRECTIONS
            .iter()
            .filter_map(move |&direction| self.neighbour(direction, size))
    }
}

#[derive(Debug, Clone)]
struct Room {
    name: char,
    recursive: Vec<Vec<char>>,
    mundane: Vec<Vec<char>>,
}

impl Room {
    fn doorway_distances(&self) -> [[Option<u64>; 4]; 4] {
        let size = self.mundane.len();
        let open_tiles = self
            .mundane
            .iter()
            .enumerate()
            .flat_map(|(y, row)| {
                row.iter()
                    .enumerate()
                    .map(move |(x, &c)| (Coordinate { x, y }, c))
            })
            .filter(|&(_, c)| c == '.')
            .map(|(coordinate, _)| coordinate)
            .collect::<FxHashSet<Coordinate>>();
        let mut grid = [[None; 4]; 4];

        for from in DIRECTIONS {
            let distances = Self::bfs(from.center(size), size, &open_tiles);

            for to in DIRECTIONS {
                grid[from.idx()][to.idx()] = distances.get(&to.center(size)).copied();
            }
        }

        grid
    }

    fn bfs(
        from: Coordinate,
        size: usize,
        open_tiles: &FxHashSet<Coordinate>,
    ) -> FxHashMap<Coordinate, u64> {
        let mut visited = FxHashMap::default();
        let mut to_visit = VecDeque::default();
        to_visit.push_back((from, 0));

        while let Some((coordinate, distance)) = to_visit.pop_front() {
            if visited.contains_key(&coordinate) {
                continue;
            }

            visited.insert(coordinate, distance);
            coordinate
                .neighbours(size)
                .filter(|neighbour| open_tiles.contains(neighbour))
                .for_each(|neighbour| to_visit.push_back((neighbour, distance + 1)));
        }

        visited
    }

    fn recursive_expand(
        &self,
        room_distances: &FxHashMap<char, [[Option<u64>; 4]; 4]>,
    ) -> [[Option<u64>; 4]; 4] {
        let context = ExpandContext {
            recursive: self.recursive.clone(),
            room_distances: room_distances.clone(),
        };
        let doorways = DIRECTIONS.map(|direction| GraphNode {
            coordinate: direction.center(self.recursive.len()),
            direction,
        });

        let mut result = [[None; 4]; 4];

        for source in &doorways {
            for target in &doorways {
                result[source.direction.idx()][target.direction.idx()] =
                    a_star(*source, target, &context).map(|(_, distance)| distance);
            }
        }

        result
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct GraphNode {
    coordinate: Coordinate,
    direction: Direction,
}

struct ExpandContext {
    recursive: Vec<Vec<char>>,
    room_distances: FxHashMap<char, [[Option<u64>; 4]; 4]>,
}

impl Graphable for GraphNode {
    type Context = ExpandContext;

    fn neighbors(&self, context: &Self::Context) -> Vec<(Self, u64)> {
        let room_name = context.recursive[self.coordinate.y][self.coordinate.x];
        let mut neighbours = Vec::default();

        // Walking inside the room (read `cost` from room_distances)
        for to in DIRECTIONS {
            if let Some(steps) = context.room_distances[&room_name][self.direction.idx()][to.idx()]
            {
                neighbours.push((
                    Self {
                        coordinate: self.coordinate,
                        direction: to,
                    },
                    steps,
                ));
            }
        }

        // Move into the adjacent room through adjacent doors (`cost` is always 1)
        if let Some(neighbour) = self
            .coordinate
            .neighbour(self.direction, context.recursive.len())
        {
            neighbours.push((
                Self {
                    coordinate: neighbour,
                    direction: self.direction.opposite(),
                },
                1,
            ));
        }

        neighbours
    }

    // A heuristic of 0 devolves A* into Dijkstra
    fn heuristic(&self, _: &Self, _: &Self::Context) -> u64 {
        0
    }
}

static ROOM_NAME_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"^Room "(?<name>\w)":$"#).expect("a valid regex"));

impl From<&str> for Room {
    fn from(room: &str) -> Self {
        let [name, recursive, mundane] = room.trim().split("\n\n").collect_vec()[..] else {
            unreachable!();
        };

        let name = ROOM_NAME_RE.captures(name).expect("the regex to match")["name"]
            .parse()
            .expect("a single char");

        let recursive = recursive
            .split('\n')
            .map(|line| line.chars().collect())
            .collect();

        let mundane = mundane
            .split('\n')
            .map(|line| line.chars().collect())
            .collect();

        Self {
            name,
            recursive,
            mundane,
        }
    }
}

#[derive(Debug, Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash)]
enum Direction {
    North,
    East,
    South,
    West,
}

impl Direction {
    const fn idx(self) -> usize {
        match self {
            Self::North => 0,
            Self::East => 1,
            Self::South => 2,
            Self::West => 3,
        }
    }

    const fn opposite(self) -> Self {
        match self {
            Self::North => Self::South,
            Self::East => Self::West,
            Self::South => Self::North,
            Self::West => Self::East,
        }
    }

    #[rustfmt::skip]
    const fn center(self, size: usize) -> Coordinate {
        let middle = size / 2;

        match self {
            Self::North => Coordinate { x: middle, y: 0 },
            Self::East => Coordinate { x: size - 1, y: middle },
            Self::South => Coordinate { x: middle, y: size - 1 },
            Self::West => Coordinate { x: 0, y: middle },
        }
    }
}

#[cfg(test)]
mod tests {
    use indoc::indoc;
    use pretty_assertions::assert_eq;

    use super::*;

    #[test]
    fn day_12_part_01_sample() {
        let sample = indoc! {r#"
            Room "T":

            92tt9
            2929t
            TTt2T
            ttt29
            99t9t

            ##.##
            ##..#
            ..#..
            #...#
            ##.##


            Room "t":

            t9tt9
            9t2tt
            t9t9t
            tt22t
            9tt29

            ##.##
            ##..#
            ..#..
            #..##
            ##.##


            Room "9":

            92229
            ttt9t
            t2ttt
            t9t29
            9tt9t

            ##.##
            ###.#
            ..#..
            #.###
            ##.##


            Room "2":

            92299
            222t2
            222t2
            9t222
            29229

            ##.##
            #..##
            ..#..
            ##..#
            ##.##
        "#};

        assert_eq!(19_472_200, solve_1(sample));
    }

    #[test]
    fn day_12_part_01_solution() {
        let input = include_str!("../../inputs/day_12.txt").trim();

        assert_eq!(917_387_126_952_128, solve_1(input));
    }

    #[test]
    fn day_12_part_02_sample() {
        solve_2();
    }

    #[test]
    fn day_12_part_02_solution() {
        solve_2();
    }
}
