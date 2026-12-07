use itertools::Itertools;
use regex::Regex;
use rustc_hash::FxHashSet;
use std::collections::VecDeque;
use std::sync::LazyLock;

const MAX_PRESSES: u32 = 3;
const MAX_DISPLAY: u32 = 9_999;

pub fn solve_1(buttons: &str) -> u32 {
    solve(buttons, false, true)
}

pub fn solve_2(buttons: &str) -> u32 {
    solve(buttons, true, false)
}

fn solve(buttons: &str, check_display: bool, check_presses: bool) -> u32 {
    let buttons = buttons.split(" ").map(Button::from).collect_vec();
    let mut seen = FxHashSet::<u32>::default();
    let mut to_visit = VecDeque::<(u32, u32)>::default();
    to_visit.push_back((0, 0));

    while let Some((display, nr_presses)) = to_visit.pop_front() {
        if seen.contains(&display) || (check_presses && nr_presses > MAX_PRESSES) {
            continue;
        }

        seen.insert(display);
        buttons
            .iter()
            .map(|button| button.press(display))
            .filter(|&new_display| !check_display || new_display <= MAX_DISPLAY)
            .for_each(|new_display| to_visit.push_back((new_display, nr_presses + 1)));
    }

    seen.iter().sum()
}

#[allow(dead_code)]
fn solve_1_combinatorics(buttons: &str) -> u32 {
    let buttons = buttons.split(" ").map(Button::from).collect_vec();

    (0..=3)
        .flat_map(|k| {
            itertools::repeat_n(buttons.iter(), k)
                .multi_cartesian_product()
                .map(|combo| combo.iter().fold(0, |acc, button| button.press(acc)))
        })
        .unique()
        .sum()
}

#[derive(Debug, Clone)]
enum Button {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(String, String),
    Octal,
    Backspace,
}

impl Button {
    fn press(&self, display: u32) -> u32 {
        match self {
            Self::Append(a) => {
                let appended = format!("{display}{a}");
                appended.parse().unwrap()
            }
            Self::Multiply(a) => display * a,
            Self::Divide(a) => display / a,
            Self::Replace(a, b) => {
                let replaced = display.to_string().replace(a, b);
                replaced.parse().unwrap()
            }
            Self::Octal => {
                let octal = format!("{:o}", display);
                octal.parse().unwrap()
            }
            Self::Backspace => display / 10,
        }
    }
}

static APPEND_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\[(?<digit_a>\d+)]$").expect("a valid regex"));
static MULTIPLY_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\[(\*(?<digit_a>\d+))]$").expect("a valid regex"));
static DIVIDE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\[(/(?<digit_a>\d+))]$").expect("a valid regex"));
static REPLACE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\[((?<digit_a>\d+)->(?<digit_b>\d+))]$").expect("a valid regex")
});

impl From<&str> for Button {
    fn from(button: &str) -> Self {
        match button {
            _ if APPEND_RE.is_match(button) => {
                let digit_a = APPEND_RE.captures(button).expect("the regex matches")["digit_a"]
                    .parse::<u32>()
                    .expect("a valid integer");
                Self::Append(digit_a)
            }
            _ if MULTIPLY_RE.is_match(button) => {
                let digit_a = MULTIPLY_RE.captures(button).expect("the regex matches")["digit_a"]
                    .parse::<u32>()
                    .expect("a valid integer");
                Self::Multiply(digit_a)
            }
            _ if DIVIDE_RE.is_match(button) => {
                let digit_a = DIVIDE_RE.captures(button).expect("the regex matches")["digit_a"]
                    .parse::<u32>()
                    .expect("a valid integer");
                Self::Divide(digit_a)
            }
            _ if REPLACE_RE.is_match(button) => {
                let captures = REPLACE_RE.captures(button).expect("the regex matches");
                let digit_a = captures["digit_a"].to_string();
                let digit_b = captures["digit_b"].to_string();
                Self::Replace(digit_a, digit_b)
            }
            "[oct]" => Self::Octal,
            "[bksp]" => Self::Backspace,
            _ => unreachable!(),
        }
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;

    #[test]
    fn day_05_part_01_sample() {
        let sample = "[9] [*9] [/2] [1->9] [oct] [bksp]";

        assert_eq!(3, Button::Append(3).press(0));
        assert_eq!(33, Button::Append(3).press(3));
        assert_eq!(0, Button::Multiply(11).press(0));
        assert_eq!(1_353, Button::Multiply(11).press(123));
        assert_eq!(16, Button::Divide(7).press(118));
        assert_eq!(2, Button::Divide(7).press(16));
        assert_eq!(
            808,
            Button::Replace("1".to_owned(), "8".to_owned()).press(101)
        );
        assert_eq!(8, Button::Replace("0".to_owned(), "8".to_owned()).press(0));
        assert_eq!(173, Button::Octal.press(123));
        assert_eq!(255, Button::Octal.press(173));
        assert_eq!(2, Button::Backspace.press(26));
        assert_eq!(0, Button::Backspace.press(2));
        assert_eq!(4_268, solve_1(sample));
    }

    #[test]
    fn day_05_part_01_solution() {
        let input = include_str!("../../inputs/day_05.txt").trim();

        assert_eq!(24_948, solve_1(input));
    }

    #[test]
    fn day_05_part_02_sample() {
        let sample = "[9] [*9] [/2] [1->9] [oct] [bksp]";

        assert_eq!(35_332_647, solve_2(sample));
    }

    #[test]
    fn day_05_part_02_solution() {
        let input = include_str!("../../inputs/day_05.txt").trim();

        assert_eq!(37_933_554, solve_2(input));
    }
}
