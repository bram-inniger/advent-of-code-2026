use itertools::Itertools;
use regex::Regex;
use std::sync::LazyLock;

pub fn solve_1(program: &str) -> i128 {
    Computer::from(program).run(2_026)
}

#[derive(Debug, Clone)]
struct Computer {
    instructions: Vec<Instruction>,
}

impl Computer {
    fn run(&self, acc_reg: i128) -> i128 {
        self.instructions
            .iter()
            .fold(acc_reg, |acc, instruction| instruction.execute(acc))
    }
}

impl From<&str> for Computer {
    fn from(program: &str) -> Self {
        let instructions = program.lines().map(Instruction::from).collect();
        Self { instructions }
    }
}

#[derive(Debug, Clone)]
struct Instruction {
    amount: i128,
    operator: Operator,
    condition: Option<Condition>,
}

impl Instruction {
    fn execute(&self, acc: i128) -> i128 {
        let should_execute = self
            .condition
            .as_ref()
            .is_none_or(|condition| match condition {
                Condition::GreaterThan(amount) => &acc > amount,
                Condition::LesserThan(amount) => &acc < amount,
            });

        if should_execute {
            match self.operator {
                Operator::Addition => acc + self.amount,
                Operator::Subtraction => self.amount - acc,
            }
        } else {
            acc
        }
    }
}

static ADDITION_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^acc = acc \+ (?<amount>-?\d+)( if acc (?<condition>[<>] (-?\d+)))?$")
        .expect("a valid regex")
});

static SUBTRACTION_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^acc = (?<amount>-?\d+) - acc( if acc (?<condition>[<>] (-?\d+)))?$")
        .expect("a valid regex")
});

impl From<&str> for Instruction {
    fn from(value: &str) -> Self {
        match value {
            _ if ADDITION_RE.is_match(value) => {
                let caps = ADDITION_RE.captures(value).expect("the regex to match");
                let amount = caps["amount"].parse().expect("a valid integer");
                let condition = caps.name("condition").map(|m| Condition::from(m.as_str()));

                Self {
                    amount,
                    operator: Operator::Addition,
                    condition,
                }
            }
            _ if SUBTRACTION_RE.is_match(value) => {
                let caps = SUBTRACTION_RE.captures(value).expect("the regex to match");
                let amount = caps["amount"].parse().expect("a valid integer");
                let condition = caps.name("condition").map(|m| Condition::from(m.as_str()));

                Self {
                    amount,
                    operator: Operator::Subtraction,
                    condition,
                }
            }
            _ => unreachable!(),
        }
    }
}

#[derive(Debug, Clone)]
enum Operator {
    Addition,
    Subtraction,
}

#[derive(Debug, Clone)]
enum Condition {
    GreaterThan(i128),
    LesserThan(i128),
}

impl From<&str> for Condition {
    fn from(condition: &str) -> Self {
        let split = condition.split(' ').collect_vec();
        let amount = split[1].parse().expect("a valid integer");
        match split[0] {
            "<" => Self::LesserThan(amount),
            ">" => Self::GreaterThan(amount),
            _ => unreachable!(),
        }
    }
}

#[cfg(test)]
mod tests {
    use indoc::indoc;
    use pretty_assertions::assert_eq;

    use super::*;

    #[test]
    fn day_11_part_01_sample() {
        let sample = indoc! {"
            acc = acc + 48 if acc < 460
            acc = 1538 - acc
            acc = 2109 - acc if acc > 1055
            acc = acc + 513
            acc = acc + -8 if acc > 1554
            acc = 3937 - acc
            acc = 4773 - acc if acc > 2385
            acc = acc + 1 if acc > 2380
            acc = 4765 - acc if acc < 2382
            acc = acc + -1 if acc < 2384
            acc = 4769 - acc if acc < 2385
            acc = acc + -359
        "};

        assert_eq!(3_545, solve_1(sample));
    }

    #[test]
    fn day_11_part_01_solution() {
        let input = include_str!("../../inputs/day_11.txt").trim();

        assert_eq!(5_227_723, solve_1(input));
    }
}
