use std::collections::HashSet;

use itertools::Itertools;
use regex::regex;

#[derive(Debug, Clone, Copy)]
enum Operation {
    Append(i32),
    Multi(i32),
    Div(i32),
    Modify(i32, i32),
    Oct,
    Bksp,
}

pub fn solve(input: &str) -> i32 {
    let operations = parse_input(input);

    (1..=3)
        .into_iter()
        .flat_map(|size| {
            operations
                .iter()
                .copied()
                .cycle()
                .take(operations.len() * 3)
                .permutations(size)
                .map(|ops| perform_operation(0, &ops))
        })
        .collect::<HashSet<_>>()
        .into_iter()
        .sum()
}

fn perform_operation(mut input: i32, operations: &[Operation]) -> i32 {
    for &op in operations {
        match op {
            Operation::Append(v) => input = input * 10 + v,
            Operation::Multi(v) => input *= v,
            Operation::Div(v) => input /= v,
            Operation::Modify(a, b) => {
                input = input
                    .to_string()
                    .chars()
                    .map(|c| {
                        let c = c.to_digit(10).unwrap() as i32;
                        if c == a { b } else { c }
                    })
                    .reduce(|acc, e| acc * 10 + e)
                    .unwrap();
            }
            Operation::Oct => input = format!("{input:o}").parse().unwrap(),
            Operation::Bksp => input /= 10,
        }
    }

    input
}

fn parse_input(input: &str) -> Vec<Operation> {
    use Operation::*;

    let append_re = regex!(r"\[(\d+)\]");
    let mult_re = regex!(r"\[\*(\d+)\]");
    let div_re = regex!(r"\[/(\d+)\]");
    let mod_re = regex!(r"\[(\d+)->(\d+)\]");

    input
        .split_whitespace()
        .map(|s| {
            if let Some(cap) = append_re.captures(s) {
                Append(
                    cap.get(1)
                        .unwrap()
                        .as_str()
                        .parse::<i32>()
                        .expect("value should be a valid number"),
                )
            } else if let Some(cap) = mult_re.captures(s) {
                Multi(
                    cap.get(1)
                        .unwrap()
                        .as_str()
                        .parse::<i32>()
                        .expect("value should be a valid number"),
                )
            } else if let Some(cap) = div_re.captures(s) {
                Div(cap
                    .get(1)
                    .unwrap()
                    .as_str()
                    .parse::<i32>()
                    .expect("value should be a valid number"))
            } else if let Some(cap) = mod_re.captures(s) {
                Modify(
                    cap.get(1)
                        .unwrap()
                        .as_str()
                        .parse::<i32>()
                        .expect("value should be a valid number"),
                    cap.get(2)
                        .unwrap()
                        .as_str()
                        .parse::<i32>()
                        .expect("value should be a valid number"),
                )
            } else if s == "[oct]" {
                Oct
            } else if s == "[bksp]" {
                Bksp
            } else {
                panic!("instruction does not match any instruction: {s:?}");
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let expected = 4268;
        let actual = solve("[9] [*9] [/2] [1->9] [oct] [bksp]");

        assert_eq!(expected, actual);
    }
}
