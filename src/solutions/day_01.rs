use itertools::Itertools;

pub fn solve_1(container_ids: &str) -> u32 {
    sort_by_count(container_ids).rev().take(3).product()
}

pub fn solve_2(container_ids: &str) -> u32 {
    sort_by_count(container_ids).take(3).product()
}

fn sort_by_count(container_ids: &str) -> impl DoubleEndedIterator<Item = u32> {
    container_ids
        .lines()
        .map(|id| id.parse().expect("id is a u32"))
        .counts()
        .into_iter()
        .sorted_by_key(|&(_, count)| count)
        .map(|(id, _)| id)
}

#[cfg(test)]
mod tests {
    use indoc::indoc;
    use pretty_assertions::assert_eq;

    use super::*;

    const SAMPLE_INPUT: &str = indoc! {"
        57
        57
        55
        57
        76
        78
        57
        45
        43
        78
        43
        76
        43
        78
        57
        45
        57
        76
        43
        43
        76
    "};

    #[test]
    fn day_01_part_01_sample() {
        assert_eq!(186_276, solve_1(SAMPLE_INPUT));
    }

    #[test]
    fn day_01_part_01_solution() {
        let input = include_str!("../../inputs/day_01.txt").trim();

        assert_eq!(108_962_172, solve_1(input));
    }

    #[test]
    fn day_01_part_02_sample() {
        assert_eq!(193_050, solve_2(SAMPLE_INPUT));
    }

    #[test]
    fn day_01_part_02_solution() {
        let input = include_str!("../../inputs/day_01.txt").trim();

        assert_eq!(7_919_340, solve_2(input));
    }
}
