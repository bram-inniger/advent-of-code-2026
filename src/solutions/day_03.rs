use rustc_hash::FxHashSet;

pub fn solve_1(map: &str) -> usize {
    solve(map, false)
}

pub fn solve_2(map: &str) -> usize {
    solve(map, true)
}

fn solve(map: &str, rotate: bool) -> usize {
    let map = Map::from(map);
    map.pairs()
        .iter()
        .filter(|(top_left, top_right)| rotate || top_left.y == top_right.y)
        .filter(|(top_left, top_right)| map.forms_square(*top_left, *top_right))
        .count()
}

#[derive(Debug, Clone)]
struct Map {
    trees: FxHashSet<Coordinate>,
}

impl Map {
    fn pairs(&self) -> Vec<(Coordinate, Coordinate)> {
        self.trees
            .iter()
            .flat_map(|&top_left| {
                self.trees
                    .iter()
                    .filter(move |&top_right| top_left.y <= top_right.y && top_left.x < top_right.x)
                    .map(move |&top_right| (top_left, top_right))
            })
            .collect()
    }

    fn forms_square(&self, top_left: Coordinate, top_right: Coordinate) -> bool {
        let dx = top_right.x - top_left.x;
        let dy = top_right.y - top_left.y;

        let bottom_left = Coordinate {
            x: top_left.x - dy,
            y: top_left.y + dx,
        };
        let bottom_right = Coordinate {
            x: top_right.x - dy,
            y: top_right.y + dx,
        };

        self.trees.contains(&bottom_left) && self.trees.contains(&bottom_right)
    }
}

impl From<&str> for Map {
    fn from(map: &str) -> Self {
        let trees = map
            .lines()
            .enumerate()
            .flat_map(|(y, line)| {
                line.chars()
                    .enumerate()
                    .filter(|(_, c)| match c {
                        '#' => true,
                        '.' => false,
                        _ => unreachable!(),
                    })
                    .map(move |(x, _)| Coordinate {
                        x: i32::try_from(x).expect("index out of i32 range"),
                        y: i32::try_from(y).expect("index out of i32 range"),
                    })
            })
            .collect();
        Self { trees }
    }
}

#[derive(Debug, Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Default)]
struct Coordinate {
    x: i32,
    y: i32,
}

#[cfg(test)]
mod tests {
    use indoc::indoc;
    use pretty_assertions::assert_eq;

    use super::*;

    #[test]
    fn day_03_part_01_sample() {
        let sample_1 = indoc! {"
            #...#
            .....
            .....
            .....
            #...#
        "};
        let sample_2 = indoc! {"
            .#..#
            .....
            .....
            .#..#
            .....
        "};
        let sample_3 = indoc! {"
            .....
            .....
            .##..
            .##..
            .....
        "};
        let sample_4 = indoc! {"
            #.###
            .##.#
            ##.##
            .#.#.
            .##.#
        "};
        let sample_5 = indoc! {"
            #..#
            .##.
            .##.
            #..#
        "};
        let sample_6 = indoc! {"
            #...#
            .....
            ..#.#
            .....
            #.#.#
        "};
        let sample_7 = indoc! {"
            #...#..
            .......
            ..#...#
            .......
            #...#..
            .......
            ..#...#
        "};
        let sample_8 = indoc! {"
            .##..
            .##.#
            .....
            #.##.
            ..##.
        "};
        let sample_9 = indoc! {"
            #.#.#
            .....
            #.#.#
            .....
            #.#.#
        "};
        let sample_10 = indoc! {"
            #####
            #####
            #####
            #####
            #####
        "};

        assert_eq!(1, solve_1(sample_1));
        assert_eq!(1, solve_1(sample_2));
        assert_eq!(1, solve_1(sample_3));
        assert_eq!(1, solve_1(sample_4));
        assert_eq!(2, solve_1(sample_5));
        assert_eq!(2, solve_1(sample_6));
        assert_eq!(2, solve_1(sample_7));
        assert_eq!(2, solve_1(sample_8));
        assert_eq!(5, solve_1(sample_9));
        assert_eq!(30, solve_1(sample_10));
    }

    #[test]
    fn day_03_part_01_solution() {
        let input = include_str!("../../inputs/day_03.txt").trim();

        assert_eq!(398, solve_1(input));
    }

    #[test]
    fn day_03_part_02_sample() {
        let sample_1 = indoc! {"
            #...#
            .....
            .....
            .....
            #...#
        "};
        let sample_2 = indoc! {"
            .#...
            ....#
            .....
            #....
            ...#.
        "};
        let sample_3 = indoc! {"
            ..#..
            .....
            #...#
            .....
            ..#..
        "};
        let sample_4 = indoc! {"
            ....#..
            .......
            #......
            .......
            ......#
            .......
            ..#....
        "};
        let sample_5 = indoc! {"
            #..#..#
            .......
            .......
            #..#..#
            .......
            .......
            #..#..#
        "};
        let sample_6 = indoc! {"
            ..#....
            ....#..
            .#....#
            ...#...
            #....#.
            ..#....
            ....#..
        "};
        let sample_7 = indoc! {"
            #.###
            .##.#
            ##.##
            .#.#.
            .##.#
        "};
        let sample_8 = indoc! {"
            #######
            #######
            #######
            #######
            #######
            #######
            #######
        "};

        assert_eq!(1, solve_2(sample_1));
        assert_eq!(1, solve_2(sample_2));
        assert_eq!(1, solve_2(sample_3));
        assert_eq!(1, solve_2(sample_4));
        assert_eq!(6, solve_2(sample_5));
        assert_eq!(6, solve_2(sample_6));
        assert_eq!(5, solve_2(sample_7));
        assert_eq!(196, solve_2(sample_8));
    }

    #[test]
    fn day_03_part_02_solution() {
        let input = include_str!("../../inputs/day_03.txt").trim();

        assert_eq!(2_076, solve_2(input));
    }
}
