use std::collections::{HashMap, HashSet, VecDeque};

type Point = (i32, i32);

pub fn solve(input: &str, starting_points: &[(i32, Point)], target: i32) -> Point {
    let grid_map = parse_input(input);

    starting_points
        .iter()
        .copied()
        .map(|(start, starting_point)| {
            (starting_point, find_shortest_path(&grid_map, start, target))
        })
        .map(|(start, path)| reachable_points(start, path.len() as i32 - 1))
        .reduce(|acc, e| acc.intersection(&e).copied().collect::<HashSet<_>>())
        .unwrap()
        .into_iter()
        .for_each(|(y, x)| println!("{y},{x}"));

    unimplemented!(
        "These are the possible solutions, I am still unsure how to get the correct one..."
    );
}

pub fn find_shortest_path(
    connections: &HashMap<i32, HashSet<i32>>,
    start: i32,
    target: i32,
) -> Vec<i32> {
    let mut history = vec![];
    let mut queue = VecDeque::from([(0, start)]);
    let mut visited = HashSet::from([start]);

    while let Some((parent, curr)) = queue.pop_front() {
        history.push((parent, curr));

        if curr == target {
            break;
        }

        for &conn in &connections[&curr] {
            if visited.insert(conn) {
                queue.push_back((history.len() - 1, conn));
            }
        }
    }

    let mut output = vec![];
    let mut idx = history.len() - 1;

    loop {
        output.push(history[idx].1);
        let (parent_idx, curr) = history[idx];

        if parent_idx == 0 && curr == start {
            break;
        }

        idx = parent_idx;
    }

    output.reverse();
    output
}

fn reachable_points(pivot: Point, steps: i32) -> HashSet<Point> {
    let mut reachable_points = HashSet::new();

    for dy in -steps..=steps {
        for dx in -steps..=steps {
            let dist = dy.abs() + dx.abs();

            if dist <= steps && dist % 2 == steps % 2 {
                reachable_points.insert((pivot.0 + dy, pivot.1 + dx));
            }
        }
    }

    reachable_points
}

fn parse_input(input: &str) -> HashMap<i32, HashSet<i32>> {
    let mut grid_map = HashMap::new();

    input
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| {
            let (lhs, rhs) = s
                .split_once('-')
                .expect("entries should be in the format: L-R1,R2,...");

            (
                lhs.parse::<i32>()
                    .unwrap_or_else(|e| panic!("{lhs} must be a valid number ({e})")),
                rhs.split(',')
                    .map(|s| {
                        s.parse::<i32>()
                            .unwrap_or_else(|e| panic!("{s} must be a valid number ({e})"))
                    })
                    .collect::<Vec<_>>(),
            )
        })
        .for_each(|(lhs, rhs)| {
            grid_map
                .entry(lhs)
                .and_modify(|v: &mut HashSet<i32>| {
                    v.extend(&rhs);
                })
                .or_insert(rhs.iter().copied().collect());

            for &light in &rhs {
                grid_map
                    .entry(light)
                    .and_modify(|v| {
                        v.insert(lhs);
                    })
                    .or_insert(HashSet::from([lhs]));
            }
        });

    grid_map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let expected = (12, 22);
        let actual = solve(
            "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3",
            &[(1, (11, 20)), (2, (10, 22)), (3, (12, 20))],
            7,
        );

        assert_eq!(expected, actual);
    }
}
