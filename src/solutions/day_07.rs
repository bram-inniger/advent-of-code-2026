use crate::util::Coordinate;
use regex::Regex;
use rustc_hash::FxHashMap;
use std::sync::LazyLock;

pub fn solve_1(instructions: &str) -> Coordinate {
    let instructions = instructions
        .lines()
        .map(Instruction::from)
        .map(|instruction| (instruction.location(), instruction))
        .collect::<FxHashMap<_, _>>();
    instructions["SHOVEL"].value(&instructions)
}

#[derive(Debug, Clone, Ord, PartialOrd, Eq, PartialEq, Hash)]
enum Instruction {
    Absolute {
        location: String,
        coordinate: Coordinate,
    },
    Relative {
        location: String,
        coordinate: Coordinate,
        from: String,
    },
    Between {
        location: String,
        between_a: String,
        between_b: String,
    },
}

impl Instruction {
    const ABSOLUTE_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(?<location>[A-Z]+) is at (?<x>\d+),(?<y>\d+)$").expect("a valid regex")
    });
    const RELATIVE_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(?<location>[A-Z]+) is (?<x>[+-]\d+),(?<y>[+-]\d+) from (?<from>[A-Z]+)$")
            .expect("a valid regex")
    });
    const BETWEEN_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"^(?<location>[A-Z]+) is between (?<between_a>[A-Z]+) and (?<between_b>[A-Z]+)$",
        )
        .expect("a valid regex")
    });

    fn location(&self) -> String {
        match self {
            Instruction::Absolute { location, .. } => location.to_owned(),
            Instruction::Relative { location, .. } => location.to_owned(),
            Instruction::Between { location, .. } => location.to_owned(),
        }
    }

    fn value(&self, instructions: &FxHashMap<String, Self>) -> Coordinate {
        match self {
            Instruction::Absolute { coordinate, .. } => *coordinate,
            Instruction::Relative {
                coordinate, from, ..
            } => {
                let from_value = instructions[from].value(instructions);
                Coordinate {
                    x: coordinate.x + from_value.x,
                    y: coordinate.y + from_value.y,
                }
            }
            Instruction::Between {
                between_a,
                between_b,
                ..
            } => {
                let between_a_value = instructions[between_a].value(instructions);
                let between_b_value = instructions[between_b].value(instructions);
                Coordinate {
                    x: (between_a_value.x + between_b_value.x) / 2,
                    y: (between_a_value.y + between_b_value.y) / 2,
                }}
        }
    }
}

impl From<&str> for Instruction {
    fn from(instruction: &str) -> Self {
        match instruction {
            _ if Self::ABSOLUTE_RE.is_match(instruction) => {
                let caps = Self::ABSOLUTE_RE
                    .captures(instruction)
                    .expect("the regex matches");
                Self::Absolute {
                    location: caps["location"].to_owned(),
                    coordinate: Coordinate {
                        x: caps["x"].parse().expect("a valid integer"),
                        y: caps["y"].parse().expect("a valid integer"),
                    },
                }
            }
            _ if Self::RELATIVE_RE.is_match(instruction) => {
                let caps = Self::RELATIVE_RE
                    .captures(instruction)
                    .expect("the regex matches");
                Self::Relative {
                    location: caps["location"].to_owned(),
                    coordinate: Coordinate {
                        x: caps["x"].parse().expect("a valid integer"),
                        y: caps["y"].parse().expect("a valid integer"),
                    },
                    from: caps["from"].to_owned(),
                }
            }
            _ if Self::BETWEEN_RE.is_match(instruction) => {
                let caps = Self::BETWEEN_RE
                    .captures(instruction)
                    .expect("the regex matches");
                Self::Between {
                    location: caps["location"].to_owned(),
                    between_a: caps["between_a"].to_owned(),
                    between_b: caps["between_b"].to_owned(),
                }
            }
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
    fn day_07_part_01_sample() {
        let sample = indoc! {"
            A is at 10606,13707
            B is +17,-161 from A
            C is -91,+60 from D
            E is at 10379,13888
            G is +0,-0 from H
            SHOVEL is between F and C
            F is at 9960,13817
            D is between E and B
        "};

        assert_eq!(Coordinate { x: 10_185, y: 13_797 }, solve_1(sample));
    }

    #[test]
    fn day_07_part_01_solution() {
        let input = include_str!("../../inputs/day_07.txt").trim();

        assert_eq!(Coordinate { x: 17_140, y: 14_715 }, solve_1(input));
    }
}
