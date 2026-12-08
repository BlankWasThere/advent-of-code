pub fn solve(input: &str) -> String {
    let (seed, mut start, len) = parse_input(input);
    start += 100000000000000;

    let phrase = seed.chars().collect::<Vec<_>>();
    let mut pass = String::with_capacity(len);

    for mut idx in start - 1..start - 1 + len {
        while idx >= phrase.len() {
            idx = normalize_idx(idx, phrase.len());
        }

        pass.push(phrase[idx]);
    }

    pass
}

fn normalize_idx(idx: usize, max: usize) -> usize {
    let n = (((8.0 * (idx - max) as f64 + 1.0).sqrt() - 1.0) / 2.0).floor() as usize + 1;
    let l = max + (n * (n - 1)) / 2;

    l + 2 * n - 2 - idx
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
        let expected = "edebcaac";
        let actual = solve(
            "\
Seed: abcde
Password start: 60
Password length: 8",
        );

        assert_eq!(expected, actual);
    }
}
