use std::collections::{HashMap, HashSet};
use std::{eprintln, format};
use std::sync::LazyLock;


use aoc::xy_coor::XYCoor;
use regex::Regex;

aoc::main!(part1, part2);

enum Instruction {
    IsAt,
    IsFrom,
    IsBetween,
}

static IS_AT_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\w+ is at (?<x>-?\d+),(?<y>-?\d+)$").unwrap()
});
static IS_FROM_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\w+ is [+-]\d+,[+-]\d+ from (?<a>\w+)$").unwrap()
});
static IS_BETWEEN_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\w+ is between (?<a>\w+) and (?<b>\w+)$").unwrap()
});


fn find_relevant_lines<'a>(lines: &'a Vec<&'a str>, line: &'a str) -> Vec<&'a str> {
    if let Some(from) = IS_FROM_REGEX.captures(line) {
        let mut v = Vec::new();
        v.push(line);

        let relevant_point_a = Regex::new(&format!(r"^{} is ", &from["a"])).unwrap();
        let new_line_a = lines.iter().find(|l| relevant_point_a.is_match(l)).unwrap();
        v.append(&mut find_relevant_lines(lines, new_line_a));
        v.push(new_line_a);

        return v
    }
    
    if let Some(between) = IS_BETWEEN_REGEX.captures(line) {
        let mut v = Vec::new();
        v.push(line);

        let relevant_point_a = Regex::new(&format!(r"^{} is ", &between["a"])).unwrap();
        let new_line_a = lines.iter().find(|l| relevant_point_a.is_match(l)).unwrap();
        v.append(&mut find_relevant_lines(lines, new_line_a));
        v.push(new_line_a);

        let relevant_point_b = Regex::new(&format!(r"^{} is ", &between["b"])).unwrap();
        let new_line_b = lines.iter().find(|l| relevant_point_b.is_match(l)).unwrap();
        v.append(&mut find_relevant_lines(lines, new_line_b));
        v.push(new_line_b);

        return v
    }

    return vec![line];
}

fn input_to_lines(input: &str) -> Vec<&str> {
    input.split("\n").filter(|s| !s.is_empty()).collect()
}


fn part1(input: &str) -> i64 {
    let _ = input;
    let lines = input_to_lines(input);
    let shovel_line = lines.iter().find(|l| l.starts_with("SHOVEL")).unwrap();
    let lines = find_relevant_lines(&lines, shovel_line);
    eprintln!("{:?}", lines);
    let mut set: HashSet<&str> = lines.iter().copied().collect();

    let mut map: HashMap<&str, XYCoor> = HashMap::new();

    for item in set.clone().into_iter() {
        if let Some(at) = IS_AT_REGEX.captures(item) {
            let x = at["x"].parse::<i64>().unwrap();
            let y = at["y"].parse::<i64>().unwrap();
            map.insert(item, XYCoor { x, y });
            set.remove(item);
        }
    }

    eprintln!("{:?}", map);
    0
}

fn part2(input: &str) -> i64 {
    let _ = input;
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

    #[test]
    fn test_is_at_regex() {
        assert_eq!(IS_AT_REGEX.is_match("QKQTC is at 18544,14060"), true);
        assert_eq!(IS_AT_REGEX.is_match("CSRN is +59,-210 from KHF"), false);
        assert_eq!(IS_AT_REGEX.is_match("NKVSB is between TQSN and HTGP"), false);
    }
    
    #[test]
    fn test_is_from_regex() {
        assert_eq!(IS_FROM_REGEX.is_match("QKQTC is at 18544,14060"), false);
        assert_eq!(IS_FROM_REGEX.is_match("CSRN is +59,-210 from KHF"), true);
        assert_eq!(IS_FROM_REGEX.is_match("NKVSB is between TQSN and HTGP"), false);
    }
    
    #[test]
    fn test_is_between_regex() {
        assert_eq!(IS_BETWEEN_REGEX.is_match("QKQTC is at 18544,14060"), false);
        assert_eq!(IS_BETWEEN_REGEX.is_match("CSRN is +59,-210 from KHF"), false);
        assert_eq!(IS_BETWEEN_REGEX.is_match("NKVSB is between TQSN and HTGP"), true);
        assert_eq!(IS_BETWEEN_REGEX.is_match("SHOVEL is between F and C"), true);
    }

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 1);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
