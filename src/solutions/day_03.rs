use itertools::Itertools;
use std::cmp::min;

pub fn solve_1(map: &str) -> usize {
    let map = Map::from(map);
    (0..map.height - 1)
        .flat_map(|y| {
            (0..map.width - 1).flat_map(move |x| {
                (1..min(map.height - y, map.width - x)).map(move |size| (x, y, size))
            })
        })
        .filter(|&(x, y, size)| map.is_square(x, y, size))
        .count()
}

#[derive(Debug, Clone)]
struct Map {
    grid: Vec<Vec<bool>>,
    width: usize,
    height: usize,
}

impl Map {
    fn from(map: &str) -> Self {
        let grid = map
            .lines()
            .map(|line| {
                line.chars()
                    .map(|c| match c {
                        '#' => true,
                        '.' => false,
                        _ => unreachable!(),
                    })
                    .collect_vec()
            })
            .collect_vec();
        let width = grid[0].len();
        let height = grid.len();

        Self {
            grid,
            width,
            height,
        }
    }

    fn is_square(&self, x: usize, y: usize, size: usize) -> bool {
        self.grid[x][y]
            && self.grid[x + size][y]
            && self.grid[x][y + size]
            && self.grid[x + size][y + size]
    }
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
}
