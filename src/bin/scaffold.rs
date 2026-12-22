use chrono::{Datelike, Local};
use indoc::indoc;
use std::env;
use std::error::Error;
use std::fs::File;
use std::io::Write;
use std::ops::Not;
use std::process::ExitCode;

/// Binary to scaffold code for a new Advent of Code day.
///
/// # How to run
///
/// This will scaffold all code for the day it is ran on:
/// ```shell
/// $ cargo run --bin scaffold
/// ```
///
/// This will scaffold all code for "Day 07":
/// ```shell
/// $ cargo run --bin scaffold -- 7
/// ```
///
/// Alternatively the binary can be built and called directly:
/// ```shell
/// $ cargo build --release
/// $ ./target/release/scaffold 7
/// ```
///
/// Optionally an environment variable `OVERWRITE` can be set,
/// this will overwrite contents of existing files,
/// normally existing files would throw an error.
fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();

    let config = match Config::build(&args) {
        Ok(config) => config,
        Err(err) => {
            eprintln!("Problem parsing arguments: {err}");
            return ExitCode::FAILURE;
        }
    };

    if let Err(e) = run(&config) {
        eprintln!("Application error: {e}");
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

struct Config {
    day: u32,
    overwrite: bool,
}

impl Config {
    fn build(args: &[String]) -> Result<Self, &'static str> {
        let day = if args.len() >= 2 {
            args[1].parse().map_err(|_| "invalid day")?
        } else {
            Local::now().day()
        };

        let overwrite = env::var("OVERWRITE").is_ok();

        Ok(Self { day, overwrite })
    }
}

fn run(config: &Config) -> Result<(), Box<dyn Error>> {
    let day = format!("day_{:0>2}", config.day);

    write_file(config, &format!("./inputs/{day}.txt"), "")?;
    write_file(config, &format!("./problems/{day}.txt"), "")?;
    write_file(
        config,
        &format!("./src/solutions/{day}.rs"),
        &TEMPLATE.replace("{}", &day),
    )?;

    append_file("./src/solutions.rs", &format!("pub mod {day};\n"))?;

    Ok(())
}

fn write_file(config: &Config, path: &str, content: &str) -> Result<(), Box<dyn Error>> {
    File::options()
        .create_new(config.overwrite.not())
        .write(true)
        .truncate(true)
        .open(path)?
        .write_all(content.as_ref())?;

    Ok(())
}

fn append_file(path: &str, content: &str) -> Result<(), Box<dyn Error>> {
    File::options()
        .append(true)
        .open(path)?
        .write_all(content.as_ref())?;

    Ok(())
}

const TEMPLATE: &str = indoc! {r#"
    pub fn solve_1(input: &str) -> u32 {
        42
    }

    #[cfg(test)]
    mod tests {
        use indoc::indoc;
        use pretty_assertions::assert_eq;

        use super::*;

        #[test]
        fn {}_part_01_sample() {
            let sample = indoc! {"
            "};

            assert_eq!(42, solve_1(sample));
        }

        #[test]
        fn {}_part_01_solution() {
            let input = include_str!("../../inputs/{}.txt").trim();

            assert_eq!(0, solve_1(input));
        }
    }
"#};
