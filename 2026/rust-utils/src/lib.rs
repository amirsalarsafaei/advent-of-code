//! Shared helpers for the Advent of Code 2026 solutions.

use std::str::FromStr;

/// Selects which of a day's bundled inputs to read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    /// The example from the puzzle statement.
    Sample,
    /// The full puzzle input.
    Test,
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
}
