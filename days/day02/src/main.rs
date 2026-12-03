use std::collections::HashMap;

aoc::main!(part1, part2);

const PATTERN: &str = "roygbv";
struct Tape {
    pub index: usize,
}
impl Tape {
    fn new() -> Self {
        Self { index: 0 }
    }

    fn curr(&self) -> char {
        PATTERN.chars().nth(self.index % PATTERN.len()).unwrap()
    }
}
impl Iterator for Tape {
    type Item = char;

    fn next(&mut self) -> Option<Self::Item> {
        self.index += 1;
        Some(self.curr())
    }
}

fn calculate_distance_from_path(input: &str) -> usize {
    let tape = input.chars().fold(Tape::new(), |mut tape, current_target| {
        tape.find(|waypoint| *waypoint == current_target);
        tape
    });
    tape.index
}

fn part1(input: &str) -> usize {
    calculate_distance_from_path(input)
}

fn part2(input: &str) -> usize {
    let occurrance_count = input
        .chars()
        .fold(HashMap::<char, usize>::new(), |mut acc, c| {
            acc.insert(c, acc.get(&c).unwrap_or(&0) + 1);
            acc
        });
    let path: Vec<&str> = Vec::new()
        .into_iter()
        .chain(["r"].repeat(*occurrance_count.get(&'r').unwrap_or(&0)))
        .chain(["v"].repeat(*occurrance_count.get(&'v').unwrap_or(&0)))
        .chain(["b"].repeat(*occurrance_count.get(&'b').unwrap_or(&0)))
        .chain(["g"].repeat(*occurrance_count.get(&'g').unwrap_or(&0)))
        .chain(["y"].repeat(*occurrance_count.get(&'y').unwrap_or(&0)))
        .chain(["o"].repeat(*occurrance_count.get(&'o').unwrap_or(&0)))
        .collect();

    calculate_distance_from_path(&path.concat())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_tape() {
        let tape = Tape::new();
        assert_eq!(tape.curr(), 'r');
        assert_eq!(tape.index, 0);
    }

    #[test]
    fn tape_moves() {
        let mut tape = Tape::new();
        assert_eq!(tape.index, 0);
        assert_eq!(tape.next(), Some('o'));
        assert_eq!(tape.index, 1);
        assert_eq!(tape.next(), Some('y'));
        assert_eq!(tape.index, 2);
        assert_eq!(tape.next(), Some('g'));
        assert_eq!(tape.index, 3);
        assert_eq!(tape.next(), Some('b'));
        assert_eq!(tape.index, 4);
        assert_eq!(tape.next(), Some('v'));
        assert_eq!(tape.index, 5);
        assert_eq!(tape.next(), Some('r'));
        assert_eq!(tape.index, 6);
    }

    #[test]
    fn part1_example() {
        let input = "roygbv";
        assert_eq!(part1(input), 11);
    }

    #[test]
    fn part1_example2() {
        let input = "vbgyor";
        assert_eq!(part1(input), 30);
    }

    #[test]
    fn part1_example3() {
        let input = "vvvvvv";
        assert_eq!(part1(input), 35);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2("vrvbvg"), 33);
    }
}
