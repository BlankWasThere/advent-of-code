use std::{cmp::Reverse, collections::HashMap};

pub fn solve(input: &str) -> u32 {
    let ids = parse_input(input);
    let mut freq_map = HashMap::new();

    for id in ids {
        freq_map
            .entry(id)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    let mut key_values = freq_map.into_iter().collect::<Vec<_>>();
    key_values.sort_unstable_by_key(|a| Reverse(a.1));

    key_values.into_iter().take(3).map(|a| a.0).product()
}

fn parse_input(input: &str) -> Vec<u32> {
    input
        .trim()
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::parse::<u32>)
        .collect::<Result<Vec<_>, _>>()
        .unwrap_or_else(|e| panic!("input should be a valid number: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let expected = 186276;
        let actual = solve(
            "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76",
        );

        assert_eq!(expected, actual);
    }
}
