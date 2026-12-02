use itertools::Itertools;
use std::collections::HashMap;

pub fn solve_1(program: &str) -> usize {
    let program = program.chars().map(|c| WayPoint::from(c)).collect_vec();
    let ordering = [
        WayPoint::R,
        WayPoint::O,
        WayPoint::Y,
        WayPoint::G,
        WayPoint::B,
        WayPoint::V,
    ]
    .into_iter()
    .enumerate()
    .map(|(a, b)| (b, a))
    .collect::<HashMap<WayPoint, usize>>();

    let mut robot = Robot::starting_position();
    for waypoint in program {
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
    fn from(c: char) -> Self {
        match c {
            'r' => WayPoint::R,
            'o' => WayPoint::O,
            'y' => WayPoint::Y,
            'g' => WayPoint::G,
            'b' => WayPoint::B,
            'v' => WayPoint::V,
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
}
