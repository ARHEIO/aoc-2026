use std::eprintln;

aoc::main!(part1, part2);

fn two_things_match(a: &[char], b: &[char]) -> bool {
    let a_vec = a.to_vec();
    let b_vec = b.to_vec();
    for idx in 0..a.len() {
        let a_char = a_vec.get(idx).unwrap();
        let b_char = b_vec.get(idx).unwrap_or(&'?');
        if a_char != &'?' && b_char != &'?' && a_char != b_char {
            return false;
        }
    }

    true
}

fn calculate_cost(barcode: &str) -> isize {
    let parts: Vec<char> = Vec::from_iter(barcode.chars());
    'outer: for chunk_size in 1..parts.len() {
        let candidate: Vec<&[char]> = parts
            .chunks(chunk_size)
            .collect();

        let iter = candidate.iter();

        // go through every pattern and make sure it matches with every other pattern
        for current in iter {
            let matches = candidate
                .iter()
                .all(|chunk| two_things_match(current, chunk));
            if !matches {
                continue 'outer;
            }
        }

        return chunk_size as isize;
    }
    parts.len() as isize
}

fn part1(input: &str) -> isize {
    input.split('\n')
        .fold(0, |sum, barcode| {
            let cost = calculate_cost(barcode);
            sum + cost
        })
}

fn part2(input: &str) -> isize {
    calculate_cost(&input.replace('\n', ""))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("rgbrgbrgbr", 3)]
    #[case("?rv", 2)]
    #[case("o??v???y", 5)]
    #[case("??bg?v??", 4)]
    #[case("??b?????", 1)]
    #[case("???", 1)]
    fn test_calculate_cost(#[case] input: &str, #[case] expected: isize) {
        assert_eq!(expected, calculate_cost(input));
    }

    const EXAMPLE: &str = "\
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 0);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
