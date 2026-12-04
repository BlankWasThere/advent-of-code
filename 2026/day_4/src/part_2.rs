use std::collections::HashMap;

pub fn solve(input: &str) -> usize {
    let code = parse_input(input);

    find_min_length(&code)
}

fn find_min_length(target: &str) -> usize {
    let mut char_map = HashMap::new();

    target
        .chars()
        .enumerate()
        .filter(|&(_, c)| c != '?')
        .for_each(|(idx, c)| {
            char_map
                .entry(c)
                .and_modify(|v: &mut Vec<usize>| v.push(idx))
                .or_insert(vec![idx]);
        });

    if char_map.is_empty() {
        return 1;
    }

    'outer: for length in char_map.len()..target.len() {
        for i in 0..length {
            let mut found = false;
            'inner: for indices in char_map.values() {
                for &idx in indices {
                    if idx % length == i {
                        if !found {
                            found = true;
                            continue 'inner;
                        } else {
                            continue 'outer;
                        }
                    }
                }
            }
        }

        return length;
    }

    target.len()
}

fn parse_input(input: &str) -> String {
    input
        .trim()
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let expected = 16;
        let actual = solve(
            "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r",
        );

        assert_eq!(expected, actual);
    }
}
