use std::collections::HashSet;

use regex::regex;

#[derive(Debug, Clone, Copy)]
enum Operation {
    Append(u32),
    Multi(u32),
    Div(u32),
    Modify(u32, u32),
    Oct,
    Bksp,
}

pub fn solve(input: &str) -> u32 {
    let operations = parse_u32(input);
    let mut outputs = HashSet::new();

    for &operation in &operations {
        perform_recur(0, &mut outputs, &operations, operation);
    }

    outputs.into_iter().sum()
}

fn perform_recur(
    input: u32,
    outputs: &mut HashSet<u32>,
    original_operations: &[Operation],
    next_operation: Operation,
) {
    let output = perform_operation(input, [next_operation]);

    if !outputs.insert(output) {
        return;
    }

    for &operation in original_operations {
        perform_recur(output, outputs, original_operations, operation);
    }
}

fn perform_operation(mut input: u32, operations: impl IntoIterator<Item = Operation>) -> u32 {
    for op in operations {
        let mut next_input = input;

        match op {
            Operation::Append(v) => next_input = next_input * 10 + v,
            Operation::Multi(v) => next_input *= v,
            Operation::Div(v) => next_input /= v,
            Operation::Modify(a, b) => {
                next_input = next_input
                    .to_string()
                    .chars()
                    .map(|c| {
                        let c = c.to_digit(10).unwrap();
                        if c == a { b } else { c }
                    })
                    .reduce(|acc, e| acc * 10 + e)
                    .unwrap();
            }
            Operation::Oct => next_input = format!("{next_input:o}").parse().unwrap(),
            Operation::Bksp => next_input /= 10,
        }

        if next_input <= 9999 {
            input = next_input;
        }
    }

    input
}

fn parse_u32(input: &str) -> Vec<Operation> {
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
                        .parse::<u32>()
                        .expect("value should be a valid number"),
                )
            } else if let Some(cap) = mult_re.captures(s) {
                Multi(
                    cap.get(1)
                        .unwrap()
                        .as_str()
                        .parse::<u32>()
                        .expect("value should be a valid number"),
                )
            } else if let Some(cap) = div_re.captures(s) {
                Div(cap
                    .get(1)
                    .unwrap()
                    .as_str()
                    .parse::<u32>()
                    .expect("value should be a valid number"))
            } else if let Some(cap) = mod_re.captures(s) {
                Modify(
                    cap.get(1)
                        .unwrap()
                        .as_str()
                        .parse::<u32>()
                        .expect("value should be a valid number"),
                    cap.get(2)
                        .unwrap()
                        .as_str()
                        .parse::<u32>()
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
        let expected = 35332647;
        let actual = solve("[9] [*9] [/2] [1->9] [oct] [bksp]");

        assert_eq!(expected, actual);
    }
}
