// This is quite slow even with parallelism.
// I spent half day to make it work only
// to find out the problem was in my euclidean distance calculation.
// I may or may not optimize it later.

use rayon::prelude::*;
use std::{
    collections::HashSet,
    sync::{Arc, Mutex},
};

pub fn solve(input: &str) -> u32 {
    let trees = parse_input(input);
    let mut squares = HashSet::new();

    trees
        .iter()
        .for_each(|&tree| find_squares(tree, &trees, &mut squares));

    squares.len() as u32
}

fn find_squares(
    pos: (usize, usize),
    trees: &HashSet<(usize, usize)>,
    squares: &mut HashSet<[(usize, usize); 4]>,
) {
    if !trees.contains(&pos) {
        return;
    }

    let visited = Arc::new(Mutex::new(squares));

    trees.into_par_iter().for_each(|&t1 @ (y1, x1)| {
        trees.into_par_iter().for_each(|&t2 @ (y2, x2)| {
            if t1 == pos || t2 == pos || t1 == t2 {
                return;
            }

            if pos == (0, 3) && t1 == (0, 6) && t2 == (3, 3) {
                println!(
                    "{} {} {}",
                    euclid_sq(t1, pos),
                    euclid_sq(t2, pos),
                    euclid_sq(t1, t2)
                );
            }

            if euclid_sq(t1, pos) != euclid_sq(t2, pos)
                || euclid_sq(t1, t2) != 2 * euclid_sq(t2, pos)
            {
                return;
            }

            if let (Some(y3), Some(x3)) =
                ((y1 + y2).checked_sub(pos.0), (x1 + x2).checked_sub(pos.1))
            {
                let t3 = (y3, x3);

                if t3 == pos || t3 == t1 || t3 == t2 {
                    return;
                }

                if trees.contains(&t3) {
                    let mut sides = [pos, t1, t2, t3];
                    sides.sort_unstable();

                    visited.clone().lock().unwrap().insert(sides);
                }
            }
        })
    });
}

fn euclid_sq((y1, x1): (usize, usize), (y2, x2): (usize, usize)) -> usize {
    x1.abs_diff(x2).pow(2) + y1.abs_diff(y2).pow(2)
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
        let expected = 196;
        let actual = solve(
            "\
#######
#######
#######
#######
#######
#######
#######",
        );

        assert_eq!(expected, actual);
    }

    #[test]
    fn test_2() {
        let expected = 6;
        let actual = solve(
            "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
        );

        assert_eq!(expected, actual);
    }
}
