use std::collections::{HashMap, HashSet, VecDeque};

pub fn solve(input: &str) -> i32 {
    let grid_map = parse_input(input);

    for &light in grid_map.keys() {
        if check_center(light, &grid_map) {
            return light;
        }
    }

    unreachable!()
}

pub fn check_center(light: i32, connections: &HashMap<i32, HashSet<i32>>) -> bool {
    let mut queue = VecDeque::from([(light, 0)]);
    let mut visited = HashSet::from([light]);

    if ![0, 4].contains(&connections[&light].len()) {
        return false;
    }

    let side = (connections.len() as f64).sqrt() as i32;

    while let Some((curr, step)) = queue.pop_front() {
        for &conn in &connections[&curr] {
            if connections[&conn].len() == 3 {
                return side / 2 == step + 1;
            }

            if visited.insert(conn) {
                queue.push_back((conn, step + 1));
            }
        }
    }

    false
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
        let expected = 6;
        let actual = solve(
            "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3",
        );

        assert_eq!(expected, actual);
    }

    #[test]
    fn test_2() {
        let expected = 13;
        let actual = solve(
            "\
1-2,6
2-3,7
3-4,8
4-5,9
5-10
6-7,11
7-8,12
8-9,13
9-10,14
10-15
11-12,16
12-13,17
13-14,18
14-15,19
15-20
16-17,21
17-18,22
18-19,23
19-20,24
20-25
21-22
22-23
23-24
24-25",
        );

        assert_eq!(expected, actual);
    }
}
