//! Shared helpers for Advent of Code 2026.

pub mod grid;
pub mod parse;
pub mod point;
pub mod xy_coor;
pub mod xy_navigator;

pub use grid::Grid;
use memory_stats::memory_stats;
pub use point::Point;

use std::fmt::Display;
use std::path::Path;
use std::time::Instant;
use std::{eprintln, println};

/// Generates `fn main` for a day: reads `input.txt` next to the day's
/// `Cargo.toml`, then runs and times both parts.
///
/// ```ignore
/// aoc::main!(part1, part2);
/// ```
#[macro_export]
macro_rules! main {
    ($part1:path, $part2:path) => {
        fn main() {
            let input = $crate::read_input(env!("CARGO_MANIFEST_DIR"));
            $crate::run("Part 1", || $part1(&input));
            $crate::run("Part 2", || $part2(&input));
        }
    };
}

/// Reads `input.txt` from the given directory, with trailing whitespace trimmed.
pub fn read_input(dir: impl AsRef<Path>) -> String {
    let path = dir.as_ref().join("input.txt");
    eprintln!("Reading from {}", path.display());
    match std::fs::read_to_string(&path) {
        Ok(s) => s.trim_end().to_string(),
        Err(e) => {
            eprintln!("Could not read {}: {e}", path.display());
            eprintln!("Paste your puzzle input into that file and try again.");
            std::process::exit(1);
        }
    }
}

/// Runs a solver, printing its answer and how long it took.
pub fn run<T: Display>(label: &str, f: impl FnOnce() -> T) {
    let start = Instant::now();
    let answer = f();
    println!(
        "{label}: {answer}  ({:.2?}, {}kb)",
        start.elapsed(),
        memory_stats().map(|s| s.physical_mem / 1024).unwrap_or(0)
    );
}
