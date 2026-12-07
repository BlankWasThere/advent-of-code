use std::{
    collections::{HashMap, HashSet},
    fmt::Display,
};

use regex::regex;
use z3::{Solver, ast};

type Map = HashMap<String, HashSet<LocationHint>>;
type Point = (i32, i32);

#[derive(Debug, Clone, PartialEq, Eq)]
struct Z3Point {
    y: ast::Real,
    x: ast::Real,
}

impl Z3Point {
    fn new(name: &str) -> Self {
        Self {
            y: ast::Real::new_const(format!("{name}_y")),
            x: ast::Real::new_const(format!("{name}_x")),
        }
    }
}

impl IntoIterator for Z3Point {
    type Item = ast::Real;

    type IntoIter = <[ast::Real; 2] as IntoIterator>::IntoIter;

    fn into_iter(self) -> Self::IntoIter {
        [self.y, self.x].into_iter()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum LocationHint {
    At(Point),
    From(Point, String),
    Between(String, String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct PrintablePoint(pub Point);

impl Display for PrintablePoint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.0.0, self.0.1)
    }
}

pub fn solve(input: &str) -> PrintablePoint {
    z3::set_global_param("parallel.enable", "true");
    z3::set_global_param("parallel.threads.max", "8");

    let map = parse_input(input);

    let solver = Solver::new();
    let mut points = HashMap::new();

    for (c_name, vals) in map {
        let c = points
            .entry(c_name.clone())
            .or_insert_with(|| Z3Point::new(&c_name))
            .clone();

        for v in vals {
            let c = c.clone();

            match v {
                LocationHint::At((y, x)) => {
                    solver.assert(c.y.eq(to_real(y)));
                    solver.assert(c.x.eq(to_real(x)));
                }

                LocationHint::From((y, x), b) => {
                    let b = points
                        .entry(b.clone())
                        .or_insert_with(|| Z3Point::new(&b))
                        .clone();

                    solver.assert((b.y + to_real(y)).eq(&c.y));
                    solver.assert((b.x + to_real(x)).eq(&c.x));
                }
                LocationHint::Between(a, b) => {
                    let a = points
                        .entry(a.clone())
                        .or_insert_with(|| Z3Point::new(&a))
                        .clone();

                    let b = points
                        .entry(b.clone())
                        .or_insert_with(|| Z3Point::new(&b))
                        .clone();

                    solver.assert((to_real(2) * &c.y).eq(&a.y + &b.y));
                    solver.assert((to_real(2) * &c.x).eq(&a.x + &b.x));
                }
            }
        }
    }

    let x_var = points["X"].clone();

    let first = solver.solutions([&x_var.y, &x_var.x], true).next().unwrap();

    let y = first[0].as_rational().unwrap().0 as i32;
    let x = first[1].as_rational().unwrap().0 as i32;

    PrintablePoint((y, x))
}

fn to_real(num: i32) -> ast::Real {
    ast::Real::from_rational(num as _, 1)
}

fn parse_input(input: &str) -> Map {
    let mut map = HashMap::new();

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
        .for_each(|(k, v)| {
            map.entry(k)
                .and_modify(|pv: &mut HashSet<LocationHint>| {
                    pv.insert(v.clone());
                })
                .or_insert_with(|| HashSet::from([v.clone()]));
        });

    map
}
