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

impl Input {
    /// Reads the input flag from the command line, defaulting to [`Input::Test`].
    pub fn from_args() -> Result<Self, InputError> {
        env::args()
            .skip(1)
            .try_fold(Self::default(), |_, flag| flag.parse())
    }
}

impl FromStr for Input {
    type Err = InputError;

    /// Parses an input flag: `--sample` or `--test`.
    fn from_str(flag: &str) -> Result<Self, Self::Err> {
        match flag {
            "--sample" => Ok(Self::Sample),
            "--test" => Ok(Self::Test),
            _ => Err(InputError(flag.to_owned())),
        }
    }
}

/// Reports a command-line argument that does not select an input.
#[derive(Clone, PartialEq, Eq)]
pub struct InputError(String);

impl fmt::Display for InputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "unexpected argument `{}`; expected `--sample` or `--test`",
            self.0
        )
    }
}

// `main` returning `Result` reports the error through `Debug`, not `Display`.
impl fmt::Debug for InputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl Error for InputError {}

/// Bundles `inputs/sample.txt` and `inputs/test.txt` from the calling crate and
/// defines `input(kind)` to select between them.
#[macro_export]
macro_rules! inputs {
    () => {
        const SAMPLE: &str = include_str!("../inputs/sample.txt");
        const TEST: &str = include_str!("../inputs/test.txt");

        /// Returns the bundled input selected by `kind`.
        pub fn input(kind: $crate::Input) -> &'static str {
            match kind {
                $crate::Input::Sample => SAMPLE,
                $crate::Input::Test => TEST,
            }
        }
    };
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
    fn defaults_to_test() {
        assert_eq!(Input::default(), Input::Test);
    }

    #[test]
    fn parses_input_flags() {
        assert_eq!("--sample".parse::<Input>().unwrap(), Input::Sample);
        assert_eq!("--test".parse::<Input>().unwrap(), Input::Test);
    }

    #[test]
    fn rejects_unknown_flags() {
        let err = "--full".parse::<Input>().unwrap_err();
        assert_eq!(
            err.to_string(),
            "unexpected argument `--full`; expected `--sample` or `--test`"
        );
    }
}
