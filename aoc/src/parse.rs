//! Input parsing helpers.

use std::str::FromStr;

/// Extracts every integer (including negatives) from a string, ignoring all
/// other characters. `"x=-3, y=12"` gives `[-3, 12]`.
pub fn ints<T: FromStr>(s: &str) -> Vec<T> {
    let mut out = Vec::new();
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let start = i;
        if bytes[i] == b'-' && bytes.get(i + 1).is_some_and(u8::is_ascii_digit) {
            i += 1;
        }
        if bytes[i].is_ascii_digit() {
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            if let Ok(n) = s[start..i].parse() {
                out.push(n);
            }
        } else {
            i = start + 1;
        }
    }
    out
}

/// Splits input into blank-line-separated blocks.
pub fn blocks(s: &str) -> Vec<&str> {
    s.split("\n\n")
        .map(str::trim)
        .filter(|b| !b.is_empty())
        .collect()
}

/// Parses each non-empty line with `FromStr`, panicking on bad input.
pub fn lines<T: FromStr>(s: &str) -> Vec<T>
where
    T::Err: std::fmt::Debug,
{
    s.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.trim().parse().expect("failed to parse line"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ints_handles_negatives_and_noise() {
        assert_eq!(ints::<i64>("x=-3, y=12 - 4"), vec![-3, 12, 4]);
    }

    #[test]
    fn blocks_split_on_blank_lines() {
        assert_eq!(blocks("a\nb\n\nc\n"), vec!["a\nb", "c"]);
    }

    #[test]
    fn lines_parse_each_line() {
        assert_eq!(lines::<u32>("1\n2\n\n3"), vec![1, 2, 3]);
    }
}
