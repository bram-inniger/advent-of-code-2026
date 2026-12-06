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
}

impl Grid {
    fn center(&self) -> u32 {
        self.lights[self.lights.len() / 2][self.lights[0].len() / 2]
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

    fn arrange(links: &FxHashMap<u32, FxHashSet<u32>>) -> Vec<Vec<u32>> {
        let dim = links.len().isqrt();
        if dim * dim != links.len() {
            panic!(
                "Expecting a square grid, but len is {} and dim is {}",
                links.len(),
                dim
            );
        }

        let mut seen = FxHashSet::<u32>::default();
        let mut grid = vec![vec![0; dim]; dim];

        // Find the first corner
        let corner = *links
            .keys()
            .find(|&&origin| Self::position(origin, links) == Position::Corner)
            .expect("a corner to exist");

        seen.insert(corner);
        grid[0][0] = corner;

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
            grid[0][x] = light;
            seen.insert(light);
        }

        // Process the rest of the grid line by line starting from the found edge
        for y in 0..dim - 1 {
            for x in 0..dim {
                let origin = grid[y][x];
                let neighbours = links[&origin]
                    .iter()
                    .filter(|neighbour| seen.contains(neighbour).not())
                    .collect_vec();
                if neighbours.len() != 1 {
                    panic!("Expected exactly 1 neighbour but got {}", neighbours.len())
                }
                let neighbour = *neighbours[0];
                grid[y+1][x] = neighbour;
                seen.insert(neighbour);
            }
        }

        grid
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
}

impl From<&[Connection]> for Grid {
    fn from(connections: &[Connection]) -> Self {
        Self {
            lights: Self::arrange(&Self::link(connections)),
        }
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
}
