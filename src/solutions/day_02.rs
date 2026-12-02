use itertools::Itertools;
use std::collections::HashMap;

pub fn solve_1(program: &str) -> usize {
    solve(program, false)
}

pub fn solve_2(program: &str) -> usize {
    solve(program, true)
}

fn solve(program: &str, sorted: bool) -> usize {
    let ordering = WayPoint::ordering();

    let program = program.chars().map(|c| WayPoint::from(c)).collect_vec();
    let processed_program = if sorted {
        program
            .into_iter()
            .sorted_by_key(|waypoint| ordering[waypoint])
            .rev()
            .collect_vec()
    } else {
        program
    };

    let mut robot = Robot::starting_position();
    for waypoint in processed_program {
        robot.move_next(waypoint, &ordering);
    }

    robot.distance
}

#[derive(Debug, Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash)]
enum WayPoint {
    R,
    O,
    Y,
    G,
    B,
    V,
}

impl WayPoint {
    fn ordering() -> HashMap<Self, usize> {
        let waypoints = [Self::R, Self::O, Self::Y, Self::G, Self::B, Self::V];
        waypoints
            .into_iter()
            .enumerate()
            .map(|(a, b)| (b, if a == 0 { waypoints.len() } else { a }))
            .collect::<HashMap<Self, usize>>()
    }

    fn from(c: char) -> Self {
        match c {
            'r' => Self::R,
            'o' => Self::O,
            'y' => Self::Y,
            'g' => Self::G,
            'b' => Self::B,
            'v' => Self::V,
            _ => unreachable!(),
        }
    }
}

#[derive(Debug, Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash)]
struct Robot {
    way_point: WayPoint,
    distance: usize,
}

impl Robot {
    fn starting_position() -> Self {
        Self {
            way_point: WayPoint::R,
            distance: 0,
        }
    }

    fn move_next(&mut self, next_way_point: WayPoint, ordering: &HashMap<WayPoint, usize>) {
        if self.way_point == next_way_point {
            self.distance += ordering.len();
        } else {
            let travelled = (ordering.len() + ordering[&next_way_point]
                - ordering[&self.way_point])
                % ordering.len();
            self.distance += travelled;
            self.way_point = next_way_point;
        }
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;

    #[test]
    fn day_02_part_01_sample() {
        let sample_1 = "obbvb";
        let sample_2 = "roygbv";
        let sample_3 = "vbgyor";
        let sample_4 = "vvvvvv";

        assert_eq!(16, solve_1(sample_1));
        assert_eq!(11, solve_1(sample_2));
        assert_eq!(30, solve_1(sample_3));
        assert_eq!(35, solve_1(sample_4));
    }

    #[test]
    fn day_02_part_01_solution() {
        let input = include_str!("../../inputs/day_02.txt").trim();

        assert_eq!(3_937, solve_1(input));
    }

    #[test]
    fn day_02_part_02_sample() {
        let sample_1 = "rybryb";
        let sample_2 = "vrvbvg";
        let sample_3 = "groovyyoyo";
        let sample_4 = "roygbvroygbvroygbv";

        assert_eq!(32, solve_2(sample_1));
        assert_eq!(33, solve_2(sample_2));
        assert_eq!(55, solve_2(sample_3));
        assert_eq!(103, solve_2(sample_4));
    }

    #[test]
    fn day_02_part_02_solution() {
        let input = include_str!("../../inputs/day_02.txt").trim();

        assert_eq!(6_397, solve_2(input));
    }
}
