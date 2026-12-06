use itertools::Itertools;
use regex::Regex;
use rustc_hash::{FxHashMap, FxHashSet};
use std::ops::Not;
use std::sync::LazyLock;

pub fn solve_1(connections: &str) -> u32 {
    let connections = connections.lines().map(Connection::from).collect_vec();
    let grid = Grid::from(&connections[..]);
    grid.center()
}

pub fn solve_2(connections: &str, light: u32, targets: &[Coordinate; 3]) -> Coordinate {
    let connections = connections.lines().map(Connection::from).collect_vec();
    let grid = Grid::from(&connections[..]);
    grid.reposition(light, targets)
}

#[derive(Debug, Clone)]
struct Connection {
    origin: u32,
    destinations: Vec<u32>,
}

impl Connection {
    const CONNECTION_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(?<origin>\d+)-(?<destinations>(\d+,)*(\d+))$").expect("a valid regex")
    });
}

impl From<&str> for Connection {
    fn from(value: &str) -> Self {
        let caps = Self::CONNECTION_RE
            .captures(value)
            .expect("the regex to match");
        let origin = caps["origin"].parse().expect("a valid integer");
        let destinations = caps["destinations"]
            .split(",")
            .map(|light| light.parse().expect("a valid integer"))
            .collect();

        Self {
            origin,
            destinations,
        }
    }
}

#[derive(Debug, Clone)]
struct Grid {
    lights: Vec<Vec<u32>>,
    dim: usize,
}

impl Grid {
    fn center(&self) -> u32 {
        self.lights[self.dim / 2][self.dim / 2]
    }

    fn link(connections: &[Connection]) -> FxHashMap<u32, FxHashSet<u32>> {
        let mut links = FxHashMap::<_, FxHashSet<_>>::default();

        for Connection {
            origin,
            destinations,
        } in connections
        {
            for destination in destinations {
                links.entry(*origin).or_default().insert(*destination);
                links.entry(*destination).or_default().insert(*origin);
            }
        }

        links
    }

    fn arrange(links: &FxHashMap<u32, FxHashSet<u32>>) -> Grid {
        let dim = links.len().isqrt();
        if dim * dim != links.len() {
            panic!(
                "Expecting a square grid, but len is {} and dim is {}",
                links.len(),
                dim
            );
        }

        let mut seen = FxHashSet::<u32>::default();
        let mut lights = vec![vec![0; dim]; dim];

        // Find the first corner
        let corner = *links
            .keys()
            .find(|&&origin| Self::position(origin, links) == Position::Corner)
            .expect("a corner to exist");

        seen.insert(corner);
        lights[0][0] = corner;

        // Follow its edge
        let mut light = corner;
        for x in 1..dim {
            light = *links[&light]
                .iter()
                .filter(|neighbour| seen.contains(neighbour).not())
                .find(|&&neighbour| {
                    [Position::Edge, Position::Corner].contains(&Self::position(neighbour, links))
                })
                .expect("an edge or corner neighbour to exist");
            lights[0][x] = light;
            seen.insert(light);
        }

        // Process the rest of the grid line by line starting from the found edge
        for y in 0..dim - 1 {
            for x in 0..dim {
                let origin = lights[y][x];
                let neighbours = links[&origin]
                    .iter()
                    .filter(|neighbour| seen.contains(neighbour).not())
                    .collect_vec();
                if neighbours.len() != 1 {
                    panic!("Expected exactly 1 neighbour but got {}", neighbours.len())
                }
                let neighbour = *neighbours[0];
                lights[y + 1][x] = neighbour;
                seen.insert(neighbour);
            }
        }

        Grid { lights, dim }
    }

    fn position(origin: u32, links: &FxHashMap<u32, FxHashSet<u32>>) -> Position {
        let neighbour_count = links
            .get(&origin)
            .map(|destinations| destinations.len())
            .unwrap_or(0);
        match neighbour_count {
            0 => Position::OutOfBounds,
            2 => Position::Corner,
            3 => Position::Edge,
            4 => Position::Inside,
            _ => unreachable!(),
        }
    }

    fn coordinate(&self, light: u32) -> Coordinate {
        (0..self.dim)
            .cartesian_product(0..self.dim)
            .find(|&(y, x)| self.lights[y][x] == light)
            .map(|(y, x)| Coordinate {
                y: i32::try_from(y).expect("y to fit into i32"),
                x: i32::try_from(x).expect("x to fit into i32"),
            })
            .expect("the coordinate to be found")
    }

    fn reposition(&self, light: u32, targets: &[Coordinate; 3]) -> Coordinate {
        let start_coordinates = [1, 2, 3, light].map(|id| self.coordinate(id));
        #[rustfmt::skip]
        let orientated_coordinates = [
            Orientation::Start,
            Orientation::Rot1,
            Orientation::Rot2,
            Orientation::Rot3,
            Orientation::FlipStart,
            Orientation::FlipRot1,
            Orientation::FlipRot2,
            Orientation::FlipRot3,
        ]
        .map(|orientation| {
            let shift = i32::try_from(self.dim - 1).expect("dimension fits into i32");
            start_coordinates.map(|coordinate| match orientation {
                    Orientation::Start => Coordinate { x: coordinate.x, y: coordinate.y },
                    Orientation::Rot1 => Coordinate { x: shift - coordinate.y, y: coordinate.x },
                    Orientation::Rot2 => Coordinate { x: shift - coordinate.x, y: shift - coordinate.y },
                    Orientation::Rot3 => Coordinate { x: coordinate.y, y: shift - coordinate.x },
                    Orientation::FlipStart => Coordinate { x: shift - coordinate.x, y: coordinate.y },
                    Orientation::FlipRot1 => Coordinate { x: shift - coordinate.y, y: shift - coordinate.x },
                    Orientation::FlipRot2 => Coordinate { x: coordinate.x, y: shift - coordinate.y },
                    Orientation::FlipRot3 => Coordinate { x: coordinate.y, y: coordinate.x },
            })
        });

        for coordinates in orientated_coordinates {
            let stretch_x = (targets[0].x - targets[1].x) / (coordinates[0].x - coordinates[1].x);
            let stretch_y = (targets[0].y - targets[1].y) / (coordinates[0].y - coordinates[1].y);
            let shift_x = targets[0].x - stretch_x * coordinates[0].x;
            let shift_y = targets[0].y - stretch_y * coordinates[0].y;

            let moved_coordinates = coordinates.map(|Coordinate { x, y }| Coordinate {
                x: stretch_x * x + shift_x,
                y: stretch_y * y + shift_y,
            });

            if moved_coordinates[2] == targets[2] {
                return moved_coordinates[3];
            }
        }

        unreachable!()
    }
}

impl From<&[Connection]> for Grid {
    fn from(connections: &[Connection]) -> Self {
        Self::arrange(&Self::link(connections))
    }
}

#[derive(Debug, Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Default)]
enum Position {
    Corner,
    Edge,
    Inside,
    #[default]
    OutOfBounds,
}

#[derive(Debug, Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Default)]
enum Orientation {
    #[default]
    Start,
    Rot1,
    Rot2,
    Rot3,
    FlipStart,
    FlipRot1,
    FlipRot2,
    FlipRot3,
}

#[derive(Debug, Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Default)]
pub struct Coordinate {
    x: i32,
    y: i32,
}

#[cfg(test)]
mod tests {
    use indoc::indoc;
    use pretty_assertions::assert_eq;

    use super::*;

    #[test]
    fn day_06_part_01_sample() {
        let sample = indoc! {"
            7-8
            6-9,8
            1-4,6
            5-7,6,2
            9-2,4
            3-1
            8-3
        "};

        assert_eq!(6, solve_1(sample));
    }

    #[test]
    fn day_06_part_01_solution() {
        let input = include_str!("../../inputs/day_06.txt").trim();

        assert_eq!(246, solve_1(input));
    }

    #[test]
    fn day_06_part_02_sample() {
        let sample = indoc! {"
            7-8
            6-9,8
            1-4,6
            5-7,6,2
            9-2,4
            3-1
            8-3
        "};
        let coordinates = [
            Coordinate { x: 11, y: 20 },
            Coordinate { x: 10, y: 22 },
            Coordinate { x: 12, y: 20 },
        ];

        assert_eq!(
            Coordinate { x: 12, y: 22 },
            solve_2(sample, 7, &coordinates)
        );
    }

    #[test]
    fn day_06_part_02_solution() {
        let input = include_str!("../../inputs/day_06.txt").trim();
        let coordinates = [
            Coordinate { x: 47, y: 30 },
            Coordinate { x: 29, y: 59 },
            Coordinate { x: 56, y: 35 },
        ];

        assert_eq!(
            Coordinate { x: 46, y: 38 },
            solve_2(input, 2_026, &coordinates)
        );
    }
}
