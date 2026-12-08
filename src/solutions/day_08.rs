use regex::Regex;
use std::sync::LazyLock;

pub fn solve_1(password: &str) -> String {
    Password::from(password).generate()
}

#[derive(Debug, Clone)]
struct Password {
    seed: String,
    start: usize,
    length: usize,
}

impl Password {
    fn generate(&self) -> String {
        let mut generated = self.seed.clone();
        let mut n = 1;

        while generated.len() < self.start + self.length {
            let append = &generated[n - 1..n + n - 1]
                .chars()
                .rev()
                .collect::<String>();
            generated.push_str(append);
            n += 1;
        }

        generated[self.start - 1..self.start + self.length - 1].to_owned()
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

        Self {
            seed: caps["seed"].to_owned(),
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
}
