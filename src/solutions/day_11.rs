use crate::util::interval::{Interval, merge};
use itertools::{Itertools, process_results};
use regex::Regex;
use std::error::Error;
use std::sync::LazyLock;

pub fn solve_1(program: &str) -> Result<i64, Box<dyn Error>> {
    Ok(Computer::try_from(program)?.run(2_026))
}

pub fn solve_2(program: &str) -> Result<i64, Box<dyn Error>> {
    Ok(Computer::try_from(program)?.count_locations(2_026))
}

#[derive(Debug, Clone)]
struct Computer {
    instructions: Vec<Instruction>,
}

impl Computer {
    fn run(&self, acc_reg: i64) -> i64 {
        self.instructions
            .iter()
            .fold(acc_reg, |acc, instruction| instruction.execute(acc))
    }

    fn count_locations(&self, item_nr: i64) -> i64 {
        let mut intervals = vec![Interval {
            start: item_nr,
            end: item_nr,
        }];

        for instruction in self.instructions.iter().rev() {
            intervals = intervals
                .iter()
                .flat_map(|interval| instruction.revert(interval))
                .collect();
            intervals = merge(&intervals);
        }

        intervals.iter().map(Interval::count).sum()
    }
}

impl TryFrom<&str> for Computer {
    type Error = Box<dyn Error>;

    fn try_from(program: &str) -> Result<Self, Self::Error> {
        let instructions = process_results(program.lines().map(Instruction::try_from), |iter| {
            iter.collect_vec()
        })?;
        Ok(Self { instructions })
    }
}

#[derive(Debug, Clone)]
struct Instruction {
    amount: i64,
    operator: Operator,
    condition: Option<Condition>,
}

impl Instruction {
    fn execute(&self, acc: i64) -> i64 {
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

    fn revert(&self, interval: &Interval) -> Vec<Interval> {
        let reverted = match self.operator {
            Operator::Addition => Interval {
                start: interval.start - self.amount,
                end: interval.end - self.amount,
            },
            Operator::Subtraction => Interval {
                start: self.amount - interval.end,
                end: self.amount - interval.start,
            },
        };

        self.condition.as_ref().map_or_else(
            || vec![reverted],
            |&condition| {
                [condition.discard(*interval), condition.keep(reverted)]
                    .into_iter()
                    .flatten()
                    .collect()
            },
        )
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

impl TryFrom<&str> for Instruction {
    type Error = Box<dyn Error>;

    fn try_from(instruction: &str) -> Result<Self, Self::Error> {
        let (caps, operator) = if let Some(caps) = ADDITION_RE.captures(instruction) {
            (caps, Operator::Addition)
        } else if let Some(caps) = SUBTRACTION_RE.captures(instruction) {
            (caps, Operator::Subtraction)
        } else {
            return Err(format!("unrecognized instruction: {instruction}").into());
        };

        let amount = caps["amount"].parse()?;
        let condition = caps
            .name("condition")
            .map(|m| Condition::try_from(m.as_str()))
            .transpose()?;

        Ok(Self {
            amount,
            operator,
            condition,
        })
    }
}

#[derive(Debug, Clone)]
enum Operator {
    Addition,
    Subtraction,
}

#[derive(Debug, Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash)]
enum Condition {
    GreaterThan(i64),
    LesserThan(i64),
}

impl Condition {
    fn keep(self, interval: Interval) -> Option<Interval> {
        match self {
            Self::GreaterThan(amount) => {
                if interval.end < amount + 1 {
                    None
                } else {
                    Some(Interval {
                        start: i64::max(amount + 1, interval.start),
                        end: interval.end,
                    })
                }
            }
            Self::LesserThan(amount) => {
                if interval.start > amount - 1 {
                    None
                } else {
                    Some(Interval {
                        start: interval.start,
                        end: i64::min(amount - 1, interval.end),
                    })
                }
            }
        }
    }

    fn discard(self, interval: Interval) -> Option<Interval> {
        match self {
            Self::GreaterThan(amount) => {
                if interval.start > amount {
                    None
                } else {
                    Some(Interval {
                        start: interval.start,
                        end: i64::min(amount, interval.end),
                    })
                }
            }
            Self::LesserThan(amount) => {
                if interval.end < amount {
                    None
                } else {
                    Some(Interval {
                        start: i64::max(amount, interval.start),
                        end: interval.end,
                    })
                }
            }
        }
    }
}

impl TryFrom<&str> for Condition {
    type Error = Box<dyn Error>;

    fn try_from(condition: &str) -> Result<Self, Self::Error> {
        let (sign, amount) = condition
            .split_once(' ')
            .ok_or("expected a valid condition")?;
        let amount = amount.parse()?;
        match sign {
            "<" => Ok(Self::LesserThan(amount)),
            ">" => Ok(Self::GreaterThan(amount)),
            _ => Err(format!("unknown sign {sign}").into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use indoc::indoc;
    use pretty_assertions::assert_eq;

    use super::*;

    #[test]
    fn day_11_part_01_sample() -> Result<(), Box<dyn Error>> {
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

        assert_eq!(3_545, solve_1(sample)?);
        Ok(())
    }

    #[test]
    fn day_11_part_01_solution() -> Result<(), Box<dyn Error>> {
        let input = include_str!("../../inputs/day_11.txt").trim();

        assert_eq!(5_227_723, solve_1(input)?);
        Ok(())
    }

    #[test]
    fn day_11_part_02_sample() -> Result<(), Box<dyn Error>> {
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

        assert_eq!(40, solve_2(sample)?);
        Ok(())
    }

    #[test]
    fn day_11_part_02_solution() -> Result<(), Box<dyn Error>> {
        let input = include_str!("../../inputs/day_11.txt").trim();

        assert_eq!(165_854_596_323_440, solve_2(input)?);
        Ok(())
    }
}
