use std::{collections::HashMap, fmt::Display};

use regex::regex;

type Point = (i32, i32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct PrintablePoint(pub Point);

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum LocationHint {
    At(Point),
    From(Point, String),
    Between(String, String),
}

impl Display for PrintablePoint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.0.0, self.0.1)
    }
}

pub fn solve(input: &str) -> PrintablePoint {
    let map = parse_input(input);
    let shovel = process_location(&map, &map["SHOVEL"]);

    PrintablePoint(shovel)
}

fn process_location(map: &HashMap<String, LocationHint>, loc: &LocationHint) -> Point {
    match loc {
        LocationHint::At(a) => *a,
        LocationHint::From(dist, b) => add_points(*dist, process_location(map, &map[b])),
        LocationHint::Between(a, b) => between_points(
            process_location(map, &map[a]),
            process_location(map, &map[b]),
        ),
    }
}

fn add_points(a: Point, b: Point) -> Point {
    (a.0 + b.0, a.1 + b.1)
}

fn between_points(a: Point, b: Point) -> Point {
    ((a.0 + b.0) / 2, (a.1 + b.1) / 2)
}

fn parse_input(input: &str) -> HashMap<String, LocationHint> {
    input
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| {
            if let Some(cap) = regex!(r"(\w+)\sis\sat\s([+-]?\d+),([+-]?\d+)").captures(s) {
                let what = cap.get(1).unwrap().as_str().to_string();
                let at_y = cap.get(2).unwrap().as_str().parse().unwrap();
                let at_x = cap.get(3).unwrap().as_str().parse().unwrap();

                (what, LocationHint::At((at_y, at_x)))
            } else if let Some(cap) =
                regex!(r"(\w+)\sis\s([+-]?\d+),([+-]?\d+)\sfrom\s(\w+)").captures(s)
            {
                let what = cap.get(1).unwrap().as_str().to_string();
                let from_y = cap.get(2).unwrap().as_str().parse().unwrap();
                let from_x = cap.get(3).unwrap().as_str().parse().unwrap();
                let from = cap.get(4).unwrap().as_str().to_string();

                (what, LocationHint::From((from_y, from_x), from))
            } else if let Some(cap) = regex!(r"(\w+)\sis\sbetween\s(\w+)\sand\s(\w+)").captures(s) {
                let what = cap.get(1).unwrap().as_str().to_string();
                let a = cap.get(2).unwrap().as_str().to_string();
                let b = cap.get(3).unwrap().as_str().to_string();

                (what, LocationHint::Between(a, b))
            } else {
                panic!("invalid location: {s:?}");
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let expected = PrintablePoint((10185, 13797));
        let actual = solve(
            "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B",
        );

        assert_eq!(expected, actual);
    }
}
