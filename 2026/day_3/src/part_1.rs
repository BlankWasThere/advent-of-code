use std::collections::HashSet;

pub fn solve(input: &str) -> u32 {
    let trees = parse_input(input);

    trees.iter().map(|&tree| find_squares(tree, &trees)).sum()
}

fn find_squares(pos: (usize, usize), trees: &HashSet<(usize, usize)>) -> u32 {
    let mut curr = false;

    let mut right = vec![];
    let mut down = vec![];

    for &tree in trees {
        if tree == pos {
            curr = true;
        } else if tree.0 == pos.0 && tree.1 > pos.1 {
            right.push(tree);
        } else if tree.1 == pos.1 && tree.0 > pos.0 {
            down.push(tree);
        }
    }

    if !curr {
        return 0;
    }

    let mut count = 0;
    for &(_, x) in &right {
        for &(y, _) in &down {
            if x - pos.1 == y - pos.0 {
                count += trees.contains(&(y, x)) as u32;
            }
        }
    }

    count
}

fn parse_input(input: &str) -> HashSet<(usize, usize)> {
    input
        .trim()
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .enumerate()
        .flat_map(|(y, s)| {
            s.chars()
                .enumerate()
                .filter_map(move |(x, c)| if c == '#' { Some((y, x)) } else { None })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let expected = 5;
        let actual = solve(
            "\
#.#.#
.....
#.#.#
.....
#.#.#",
        );

        assert_eq!(expected, actual);
    }
    #[test]
    fn test_2() {
        let expected = 30;
        let actual = solve(
            "\
#####
#####
#####
#####
#####",
        );

        assert_eq!(expected, actual);
    }
}
