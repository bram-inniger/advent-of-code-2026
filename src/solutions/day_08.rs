use crate::util::isqrt;
use itertools::Itertools;
use regex::Regex;
use std::sync::LazyLock;

pub fn solve_1(password: &str) -> String {
    Password::from(password).generate()
}

pub fn solve_2(password: &str) -> String {
    Password::from(password)
        .with_offset(100_000_000_000_000)
        .generate()
}

#[derive(Debug, Clone)]
struct Password {
    seed: Vec<char>,
    seed_len: u64,
    start: u64,
    length: u64,
}

impl Password {
    fn generate(&self) -> String {
        (self.start - 1..self.start + self.length - 1)
            .map(|idx| self.char_at(idx))
            .collect()
    }

    const fn with_offset(mut self, offset: u64) -> Self {
        self.start += offset;
        self
    }

    fn char_at(&self, mut idx: u64) -> char {
        // Keep working backwards from the current idx to the idx of the char that mapped to it
        while idx >= self.seed_len {
            // Find the step N that generated the char at this idx, rounding up
            let n = (isqrt(8 * (idx - self.seed_len + 1) + 1) - 1) / 2;
            let n = if n * (n + 1) / 2 < (idx - self.seed_len + 1) {
                n + 1
            } else {
                n
            };

            // Find the relative index of this char inside its whole N interval
            let interval_start = ((n - 1) * n / 2) + self.seed_len;
            let rel_idx = idx - interval_start;

            // Calculate the original interval that generated this N's
            let source_start = n - 1;
            let source_end_incl = source_start + n - 1;

            // Map the idx to the idx of the char from the previous interval that maps to this
            let new_idx = source_end_incl - rel_idx;
            idx = new_idx;
        }

        // The process is done when it reaches the original seed interval
        self.seed[usize::try_from(idx).expect("the idx to fit into usize")]
    }
}

static PASSWORD_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^Seed: (?<seed>[a-z]+)\nPassword start: (?<start>\d+)\nPassword length: (?<length>\d+)$",
    )
    .expect("a valid regex")
});

impl From<&str> for Password {
    fn from(password: &str) -> Self {
        let caps = PASSWORD_RE
            .captures(password.trim())
            .expect("the regex to match");

        let seed = caps["seed"].chars().collect_vec();
        let seed_len: u64 = u64::try_from(seed.len()).expect("the seed length to fit in u46");
        Self {
            seed,
            seed_len,
            start: caps["start"].parse().expect("a valid integer"),
            length: caps["length"].parse().expect("a valid integer"),
        }
    }
}

#[cfg(test)]
mod tests {
    use indoc::indoc;
    use pretty_assertions::assert_eq;

    use super::*;

    #[test]
    fn day_08_part_01_sample() {
        let sample = indoc! {"
            Seed: abcde
            Password start: 60
            Password length: 8
        "};

        assert_eq!("dceacbed", solve_1(sample));
    }

    #[test]
    fn day_08_part_01_solution() {
        let input = include_str!("../../inputs/day_08.txt").trim();

        assert_eq!("sjgdckfjgdpsdcsj", solve_1(input));
    }

    #[test]
    fn day_08_part_02_sample() {
        let sample = indoc! {"
            Seed: abcde
            Password start: 60
            Password length: 8
        "};

        assert_eq!("edebcaac", solve_2(sample));
    }

    #[test]
    fn day_08_part_02_solution() {
        let input = include_str!("../../inputs/day_08.txt").trim();

        assert_eq!("psgcdpskfjjscdps", solve_2(input));
    }
}
