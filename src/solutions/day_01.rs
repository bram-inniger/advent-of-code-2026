use std::ops::Mul;
use itertools::Itertools;
use std::str::FromStr;

pub fn solve_1(container_ids: &[&str]) -> u32 {
    sort_by_count(container_ids)
        .rev()
        .take(3)
        .fold(1, u32::mul)
}

pub fn solve_2(container_ids: &[&str]) -> u32 {
    sort_by_count(container_ids)
        .take(3)
        .fold(1, u32::mul)
}

fn sort_by_count(container_ids: &[&str]) -> impl DoubleEndedIterator<Item = u32> {
    container_ids
        .iter()
        .map(|id| u32::from_str(id).expect("id is a u32"))
        .counts()
        .into_iter()
        .sorted_by_key(|(_, count)| *count)
        .map(|(id, _)| id)
}

#[cfg(test)]
mod tests {
    use itertools::Itertools;

    use super::*;

    #[test]
    fn day_01_part_01_sample() {
        #[rustfmt::skip]
        let sample = vec![
            "57",
            "57",
            "55",
            "57",
            "76",
            "78",
            "57",
            "45",
            "43",
            "78",
            "43",
            "76",
            "43",
            "78",
            "57",
            "45",
            "57",
            "76",
            "43",
            "43",
            "76",
        ];

        assert_eq!(186_276, solve_1(&sample));
    }

    #[test]
    fn day_01_part_01_solution() {
        let input = include_str!("../../inputs/day_01.txt")
            .lines()
            .collect_vec();

        assert_eq!(108_962_172, solve_1(&input));
    }

    #[test]
    fn day_01_part_02_sample() {
        #[rustfmt::skip]
        let sample = vec![
            "57",
            "57",
            "55",
            "57",
            "76",
            "78",
            "57",
            "45",
            "43",
            "78",
            "43",
            "76",
            "43",
            "78",
            "57",
            "45",
            "57",
            "76",
            "43",
            "43",
            "76",
        ];

        assert_eq!(193_050, solve_2(&sample));
    }

    #[test]
    fn day_01_part_02_solution() {
        let input = include_str!("../../inputs/day_01.txt")
            .lines()
            .collect_vec();

        assert_eq!(7_919_340, solve_2(&input));
    }
}
