//! Shared helpers for the Advent of Code 2026 solutions.

use std::{env, error::Error, fmt, str::FromStr};

/// Selects which of a day's bundled inputs to read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Input {
    /// The example from the puzzle statement.
    Sample,
    /// The full puzzle input.
    #[default]
    Test,
}

/// Selects which part of a day to run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    One,
    Two,
}

/// Command-line options of a day's binary.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Args {
    pub input: Input,
    /// `None` runs both parts.
    pub part: Option<Part>,
}

impl Args {
    /// Reads the options from the process arguments.
    pub fn from_env() -> Result<Self, ArgError> {
        Self::parse(env::args().skip(1))
    }

    /// Parses `1` or `2` to pick a part and `--sample` or `--test` to pick an input.
    pub fn parse<I, S>(args: I) -> Result<Self, ArgError>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        args.into_iter()
            .try_fold(Self::default(), |mut parsed, arg| {
                match arg.as_ref() {
                    "--sample" => parsed.input = Input::Sample,
                    "--test" => parsed.input = Input::Test,
                    "1" => parsed.part = Some(Part::One),
                    "2" => parsed.part = Some(Part::Two),
                    other => return Err(ArgError(other.to_owned())),
                }
                Ok(parsed)
            })
    }
}

/// Reports a command-line argument that `Args` does not accept.
#[derive(Clone, PartialEq, Eq)]
pub struct ArgError(String);

impl fmt::Display for ArgError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "unexpected argument `{}`; expected `1`, `2`, `--sample` or `--test`",
            self.0
        )
    }
}

// `main` returning `Result` reports the error through `Debug`, not `Display`.
impl fmt::Debug for ArgError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl Error for ArgError {}

/// Bundles `inputs/sample.txt` and `inputs/test.txt` next to the calling file
/// and defines `input(kind)` to select between them.
#[macro_export]
macro_rules! inputs {
    () => {
        const SAMPLE: &str = include_str!("inputs/sample.txt");
        const TEST: &str = include_str!("inputs/test.txt");

        /// Returns the bundled input selected by `kind`.
        fn input(kind: $crate::Input) -> &'static str {
            match kind {
                $crate::Input::Sample => SAMPLE,
                $crate::Input::Test => TEST,
            }
        }
    };
}

/// Parses the process arguments and prints the answers of the selected parts.
pub fn run<A, B>(
    input: impl Fn(Input) -> &'static str,
    part1: impl Fn(&str) -> A,
    part2: impl Fn(&str) -> B,
) -> Result<(), ArgError>
where
    A: fmt::Display,
    B: fmt::Display,
{
    let args = Args::from_env()?;
    let input = input(args.input);
    if args.part != Some(Part::Two) {
        println!("part 1: {}", part1(input));
    }
    if args.part != Some(Part::One) {
        println!("part 2: {}", part2(input));
    }
    Ok(())
}

/// Parses each line of `input` into a `T`.
pub fn parse_lines<T>(input: &str) -> Result<Vec<T>, T::Err>
where
    T: FromStr,
{
    input.lines().map(str::parse).collect()
}

/// Parses each whitespace-separated token of `input` into a `T`.
pub fn parse_tokens<T>(input: &str) -> Result<Vec<T>, T::Err>
where
    T: FromStr,
{
    input.split_whitespace().map(str::parse).collect()
}

/// Parses each line of `input` as whitespace-separated tokens.
pub fn parse_rows<T>(input: &str) -> Result<Vec<Vec<T>>, T::Err>
where
    T: FromStr,
{
    input
        .lines()
        .map(|line| line.split_whitespace().map(str::parse).collect())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_lines() {
        assert_eq!(parse_lines::<u32>("1\n2\n3\n").unwrap(), [1, 2, 3]);
    }

    #[test]
    fn parses_tokens() {
        assert_eq!(parse_tokens::<u32>("1 2\n3").unwrap(), [1, 2, 3]);
    }

    #[test]
    fn parses_rows() {
        assert_eq!(
            parse_rows::<u32>("1 2\n3 4\n").unwrap(),
            [vec![1, 2], vec![3, 4]]
        );
    }

    #[test]
    fn defaults_to_test_input_and_both_parts() {
        let args = Args::parse::<_, &str>([]).unwrap();
        assert_eq!(args.input, Input::Test);
        assert_eq!(args.part, None);
    }

    #[test]
    fn parses_flags() {
        let args = Args::parse(["2", "--sample"]).unwrap();
        assert_eq!(args.input, Input::Sample);
        assert_eq!(args.part, Some(Part::Two));
    }

    #[test]
    fn rejects_unknown_flags() {
        let err = Args::parse(["--full"]).unwrap_err();
        assert_eq!(
            err.to_string(),
            "unexpected argument `--full`; expected `1`, `2`, `--sample` or `--test`"
        );
    }
}
