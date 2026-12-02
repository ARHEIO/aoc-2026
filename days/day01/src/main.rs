use std::collections::HashMap;

aoc::main!(part1, part2);

/**
 * The 'a is part of the lifetime. The output vec is returning a _reference_ to the actual value,
 * but in Rustland, exiting a curlybrace-block means that anything in that block gets dropped from memory.
 * What this means is that you can't create something and then return a reference to it:
 * ```
 * fn get_thing() -> &i64 {
 *   let a = 10i64;
 *   &a
 * }
 * ```
 * What you can do is create a lifetime with 'a and attach it to anything using the _same underlying data_.
 * You're effectively promising the compiler that the set of pointers you're returning will still
 * point at actual data.
 *
 * The alternative would be to cast `&str` to `String` but that involves more memory usage.
 */
fn get_sorted_vec<'a>(input: &Vec<&'a str>) -> Vec<(&'a str, i64)> {
    let numbers_map: HashMap<&str, i64> =
        input
            .iter()
            .fold(HashMap::<&str, i64>::new(), |mut map, &num| {
                map.insert(num, map.get(num).unwrap_or(&0) + 1);
                map
            });
    let mut output = Vec::from_iter(numbers_map);
    output.sort_by_key(|x| x.1);
    output
}

fn get_number_at_index(idx: usize, vec: &Vec<(&str, i64)>) -> i64 {
    vec.get(idx).unwrap().0.parse::<i64>().unwrap()
}

fn part1(input: &str) -> i64 {
    let numbers: Vec<&str> = input.split("\n").collect();
    let sorted = get_sorted_vec(&numbers);
    let last_index = sorted.len() - 1;

    get_number_at_index(last_index, &sorted)
        * get_number_at_index(last_index - 1, &sorted)
        * get_number_at_index(last_index - 2, &sorted)
}

fn part2(input: &str) -> i64 {
    let numbers: Vec<&str> = input.split("\n").collect();
    let sorted = get_sorted_vec(&numbers);

    get_number_at_index(0, &sorted)
        * get_number_at_index(1, &sorted)
        * get_number_at_index(2, &sorted)
}

#[cfg(test)]
mod tests {
    use super::*;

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
