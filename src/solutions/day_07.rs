use crate::util::Coordinate;
use itertools::Itertools;
use regex::Regex;
use rustc_hash::FxHashMap;
use std::sync::LazyLock;
use z3::ast::Real;
use z3::{Model, SatResult, Solver};

pub fn solve_1(instructions: &str) -> Coordinate {
    solve(instructions, "SHOVEL")
}

pub fn solve_2(instructions: &str) -> Coordinate {
    solve(instructions, "X")
}

fn solve(instructions: &str, location: &str) -> Coordinate {
    let instructions = instructions.lines().map(Instruction::from).collect_vec();
    let solver = Solver::new();
    let mut variables = FxHashMap::default();

    for instruction in &instructions {
        instruction.add_constraint(&solver, &mut variables);
    }

    assert_eq!(solver.check(), SatResult::Sat);
    let model = solver.get_model().expect("a model for the instructions");
    let Z3Coordinate { x, y } = variables_of(location, &mut variables);

    Coordinate {
        x: value_of(&x, &model),
        y: value_of(&y, &model),
    }
}

fn variables_of(location: &str, variables: &mut FxHashMap<String, Z3Coordinate>) -> Z3Coordinate {
    variables
        .entry(location.to_owned())
        .or_insert_with(|| Z3Coordinate {
            x: Real::new_const(format!("{location}.x")),
            y: Real::new_const(format!("{location}.y")),
        })
        .clone()
}

fn value_of(variable: &Real, model: &Model) -> i32 {
    let (numerator, denominator) = model
        .eval(variable, true)
        .and_then(|value| value.as_rational())
        .expect("a concrete value");

    i32::try_from(numerator / denominator).expect("an integer value")
}

#[derive(Debug, Clone)]
enum Instruction {
    Absolute {
        location: String,
        coordinate: Z3Coordinate,
    },
    Relative {
        location: String,
        coordinate: Z3Coordinate,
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

    fn add_constraint(&self, solver: &Solver, variables: &mut FxHashMap<String, Z3Coordinate>) {
        match self {
            Instruction::Absolute {
                location,
                coordinate,
            } => {
                let Z3Coordinate { x: l_x, y: l_y } = variables_of(location, variables);
                solver.assert(l_x.eq(coordinate.x.clone()));
                solver.assert(l_y.eq(coordinate.y.clone()));
            }
            Instruction::Relative {
                location,
                coordinate,
                from,
            } => {
                let Z3Coordinate { x: l_x, y: l_y } = variables_of(location, variables);
                let Z3Coordinate { x: f_x, y: f_y } = variables_of(from, variables);
                solver.assert(l_x.eq(Real::add(&[f_x, coordinate.x.clone()])));
                solver.assert(l_y.eq(Real::add(&[f_y, coordinate.y.clone()])));
            }
            Instruction::Between {
                location,
                between_a,
                between_b,
            } => {
                let Z3Coordinate { x: l_x, y: l_y } = variables_of(location, variables);
                let Z3Coordinate { x: a_x, y: a_y } = variables_of(between_a, variables);
                let Z3Coordinate { x: b_x, y: b_y } = variables_of(between_b, variables);
                solver.assert(
                    Real::mul(&[Real::from_rational(2, 1), l_x]).eq(Real::add(&[a_x, b_x])),
                );
                solver.assert(
                    Real::mul(&[Real::from_rational(2, 1), l_y]).eq(Real::add(&[a_y, b_y])),
                );
            }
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
                let x = Real::from_rational(caps["x"].parse().expect("a valid integer"), 1);
                let y = Real::from_rational(caps["y"].parse().expect("a valid integer"), 1);
                Self::Absolute {
                    location: caps["location"].to_owned(),
                    coordinate: Z3Coordinate { x, y },
                }
            }
            _ if Self::RELATIVE_RE.is_match(instruction) => {
                let caps = Self::RELATIVE_RE
                    .captures(instruction)
                    .expect("the regex matches");
                let x = Real::from_rational(caps["x"].parse().expect("a valid integer"), 1);
                let y = Real::from_rational(caps["y"].parse().expect("a valid integer"), 1);
                Self::Relative {
                    location: caps["location"].to_owned(),
                    coordinate: Z3Coordinate { x, y },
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

#[derive(Debug, Clone)]
struct Z3Coordinate {
    x: Real,
    y: Real,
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

        assert_eq!(
            Coordinate {
                x: 10_185,
                y: 13_797,
            },
            solve_1(sample)
        );
    }

    #[test]
    fn day_07_part_01_solution() {
        let input = include_str!("../../inputs/day_07.txt").trim();

        assert_eq!(
            Coordinate {
                x: 17_140,
                y: 14_715,
            },
            solve_1(input)
        );
    }

    #[test]
    fn day_07_part_02_sample() {
        // No sample inputs given
    }

    #[test]
    fn day_07_part_02_solution() {
        let input = include_str!("../../inputs/day_07.txt").trim();

        assert_eq!(
            Coordinate {
                x: 13_744,
                y: 12_365,
            },
            solve_2(input)
        );
    }
}
