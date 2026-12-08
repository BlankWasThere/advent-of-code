pub fn solve(input: &str) -> String {
    let (seed, start, len) = parse_input(input);
    let mut n = 1;

    let mut phrase = seed.chars().collect::<Vec<_>>();
    while phrase.len() < start + len {
        phrase.append(&mut phrase[n - 1..2 * n - 1].iter().copied().rev().collect());
        n += 1;
    }

    phrase[start - 1..start + len - 1].iter().collect()
}

fn parse_input(input: &str) -> (String, usize, usize) {
    let [seed, start, len]: [&str; 3] = input
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.split_whitespace().last().unwrap())
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();

    (
        seed.to_string(),
        start
            .parse()
            .unwrap_or_else(|_| panic!("`{start}` must be a valid number")),
        len.parse()
            .unwrap_or_else(|_| panic!("`{len}` must be a valid number")),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let expected = "dceacbed";
        let actual = solve(
            "\
Seed: abcde
Password start: 60
Password length: 8",
        );

        assert_eq!(expected, actual);
    }
}
