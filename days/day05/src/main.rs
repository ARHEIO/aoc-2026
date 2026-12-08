use std::{collections::HashSet, vec};

use regex::Regex;

aoc::main!(part1, part2);

fn split_input(input: &str) -> Vec<String> {
    input
        .replace("[", "")
        .replace("]", "")
        .split(" ")
        .map(|s| s.to_string())
        .collect()
}

fn appender_builder(input: &str) -> impl Fn(String) -> String {
    move |current| {
        if current.eq("0") {
            return input.to_string();
        }
        format!("{}{}", current.clone(), input)
    }
}

fn multiplier_builder(input: &str) -> impl Fn(String) -> String {
    let real_input = input.replace("*", "");
    move |current| {
        format!(
            "{}",
            current.parse::<i64>().unwrap() * real_input.parse::<i64>().unwrap()
        )
    }
}

fn division_builder(input: &str) -> impl Fn(String) -> String {
    let real_input = input.replace("/", "");
    move |current| {
        format!(
            "{}",
            current.parse::<i64>().unwrap() / real_input.parse::<i64>().unwrap()
        )
    }
}

fn replacement_builder(input: &str) -> impl Fn(String) -> String {
    let replacements: Vec<&str> = input.split("->").collect();
    move |current| current.replace(replacements[0], replacements[1])
}

fn octal_builder() -> impl Fn(String) -> String {
    move |current| {
        format!("{:o}", current.parse::<i64>().unwrap())
            .parse()
            .unwrap()
    }
}

fn bksp_builder() -> impl Fn(String) -> String {
    move |current| {
        if current.len() == 1 {
            return "0".to_string();
        }
        let mut new_current = current.clone();
        new_current.pop();
        new_current.to_string()
    }
}

fn apply_button(current: String, button: &str) -> String {
    if button.starts_with("/") {
        return division_builder(button)(current);
    }
    if button.starts_with("*") {
        return multiplier_builder(button)(current);
    }
    if button.contains("->") {
        return replacement_builder(button)(current);
    }
    if button.contains("oct") {
        return octal_builder()(current);
    }
    if button.contains("bksp") {
        return bksp_builder()(current);
    }
    return appender_builder(button)(current);
}

const ZERO: &str = "0";

fn part1(input: &str) -> i64 {
    let _max_presses = 3;
    let buttons = split_input(input);

    // only allow appending or transmuting `0` to something else
    let valid_first_button_re = Regex::new(r"^(0->)?[1-9]$").unwrap();
    let valid_first_buttons: Vec<&String> = buttons
        .iter()
        .filter(|button| valid_first_button_re.is_match(button))
        .collect();

    // so we know what valid second buttons pushes we can do
    let outcomes: Vec<String> = valid_first_buttons
        .iter()
        .map(|but| {
            if but.contains("->") {
                return replacement_builder(but)(ZERO.to_string());
            }
            appender_builder(but)(ZERO.to_string())
        })
        .collect();

    let valid_second_button_re = Regex::new(&format!(
        r"^(oct|[{}]->[0-9]|[*/]?[0-9])$",
        outcomes.concat()
    ))
    .unwrap();
    let valid_second_buttons: Vec<&String> = buttons
        .iter()
        .filter(|button| valid_second_button_re.is_match(button))
        .collect();

    let mut perms: Vec<Vec<String>> = Vec::new();

    for second_press in valid_second_buttons.iter() {
        for first_press in valid_first_buttons.iter() {
            perms.push(vec![(*first_press).clone(), (*second_press).clone()]);
        }
    }

    for final_press in buttons.iter() {
        for second_press in valid_second_buttons.iter() {
            for first_press in valid_first_buttons.iter() {
                perms.push(vec![
                    (*first_press).clone(),
                    (*second_press).clone(),
                    final_press.clone(),
                ]);
            }
        }
    }

    let output: HashSet<String> = perms.iter().fold(HashSet::new(), |mut set, buttons| {
        let resuliting_number = buttons.iter().fold("0".to_string(), |running_sum, but| {
            apply_button(running_sum, but)
        });
        set.insert(resuliting_number);
        set
    });

    output
        .iter()
        .fold(0i64, |sum, cur| sum + cur.parse::<i64>().unwrap())
}

const MAX_DIGITS: usize = 4;

fn push_buttons(number: &str, buttons: &[String], seen: &mut HashSet<String>) {
    // given the current number
    for button in buttons {
        // press each button for that number
        let new_number = apply_button(number.to_string(), button);
        // if the result is too long, continue
        if new_number.len() > MAX_DIGITS {
            continue;
        }
        // else if it's a new number that we haven't seen before (thank you HashSet::insert)
        if seen.insert(new_number.clone()) {
            // then apply each button to that number
            push_buttons(&new_number, buttons, seen);
        }
    }
}

fn part2(input: &str) -> i64 {
    let buttons = split_input(input);
    let mut seen = HashSet::from([ZERO.to_string()]);

    // mutates `seen` to get a list of numbers
    push_buttons(ZERO, &buttons, &mut seen);

    seen.iter()
        .fold(0i64, |sum, cur| sum + cur.parse::<i64>().unwrap())
}

#[cfg(test)]
mod tests {
    use std::vec;

    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_appender_builder() {
        let x = "9".to_string();
        let func = appender_builder(&x);
        assert_eq!(func("7".to_string()), "79".to_string());
    }

    #[test]
    fn test_multiplier_builder() {
        let x = "9".to_string();
        let func = multiplier_builder(&x);
        assert_eq!(func("7".to_string()), "63".to_string());
    }

    #[test]
    fn test_division_builder() {
        let x = "9".to_string();
        let func = division_builder(&x);
        assert_eq!(func("19".to_string()), "2".to_string());
    }

    #[test]
    fn test_replacement_builder() {
        let x = "4->9".to_string();
        let func = replacement_builder(&x);
        assert_eq!(func("47".to_string()), "97".to_string());
    }

    #[test]
    fn test_octal_builder() {
        let func = octal_builder();
        assert_eq!(func("123".to_string()), "173".to_string());
    }

    #[test]
    fn test_bksp_builder() {
        let func = bksp_builder();
        assert_eq!(func("123".to_string()), "12".to_string());
    }

    #[test]
    fn test_split_input() {
        let expected: Vec<String> = vec!["9", "*9", "/2", "1->9", "oct", "bksp"]
            .into_iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(split_input(EXAMPLE), expected);
    }

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 4268);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 35332647);
    }
}
