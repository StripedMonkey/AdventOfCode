use std::{
    collections::{HashMap, HashSet},
    ops::{Add as _, Mul},
};

use rs_2026_07::*;
use z3::{Solver, ast::Int, ast::Real};

fn main() {
    let input = rs_2026_07::static_read("input1.txt");
    let constraints = parse(&input);
    let to_locate = "X";
    let constraints = filter_unseen(constraints, to_locate);
    let x = solve_for_idx(to_locate, 0, &constraints);
    let y = solve_for_idx(to_locate, 1, &constraints);
    let (Some(x), Some(y)) = (x, y) else {
        panic!("No shovel");
    };
    println!("{x},{y}");
}

#[derive(Debug)]
enum Constraint<'a> {
    Position(i32, i32),
    Offset(&'a str, (i32, i32)),
    Between(&'a str, &'a str),
}
/*
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
 */
fn parse(input: &str) -> Vec<(&str, Constraint<'_>)> {
    let mut constraints = Vec::new();
    for line in input.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        match &parts[..] {
            &[name, "is", "at", xy] => {
                let coords: Vec<&str> = xy.split(',').collect();
                let x: i32 = coords[0].parse().unwrap();
                let y: i32 = coords[1].parse().unwrap();
                constraints.push((name, Constraint::Position(x, y)));
            }
            &[name, "is", dxy, "from", other] => {
                let coords: Vec<&str> = dxy.split(',').collect();
                let dx: i32 = coords[0].parse().unwrap();
                let dy: i32 = coords[1].parse().unwrap();
                constraints.push((name, Constraint::Offset(other, (dx, dy))));
            }
            &[name, "is", "between", a, "and", b] => {
                constraints.push((name, Constraint::Between(a, b)));
            }
            _ => panic!("Unexpected line format: {}", line),
        }
    }
    constraints
}

fn filter_unseen<'a>(
    constraints: Vec<(&'a str, Constraint<'a>)>,
    key: &'a str,
) -> Vec<(&'a str, Constraint<'a>)> {
    let mut queue = Vec::new();
    queue.push(key);
    let mut result = Vec::new();
    let mut seen = HashSet::new();
    while let Some(current) = queue.pop() {
        if !seen.insert(current) {
            continue;
        }
        for &(name, ref constraint) in &constraints {
            let operands: Vec<&str> = match constraint {
                Constraint::Offset(other, _) => vec![other],
                Constraint::Between(a, b) => vec![a, b],
                Constraint::Position(_, _) => vec![],
            };
            // keep if `current` is the subject OR one of the operands
            if name == current || operands.contains(&current) {
                result.push(name);
                for n in std::iter::once(name).chain(operands.into_iter()) {
                    if n != current {
                        queue.push(n);
                    }
                }
            }
        }
    }
    constraints
        .into_iter()
        .filter(|(name, _)| result.contains(name))
        .collect()
}

fn solve_for_idx(key: &str, idx: usize, constraints: &Vec<(&str, Constraint)>) -> Option<f64> {
    let variables = constraints
        .iter()
        .map(|&(name, ref c)| {
            let mut names = vec![name];
            match &c {
                Constraint::Position(_, _) => {}
                Constraint::Offset(other, _) => {
                    names.push(other);
                }
                Constraint::Between(a, b) => {
                    names.push(a);
                    names.push(b);
                }
            }
            names
        })
        .flatten()
        .collect::<HashSet<_>>();
    let variables = variables
        .into_iter()
        .map(|name| (name, Real::fresh_const(name)))
        .collect::<HashMap<_, _>>();
    let solver = Solver::new();

    for (name, constraint) in constraints {
        let variable = &variables[name];
        match constraint {
            &Constraint::Position(x, y) => {
                let xy = [x, y];
                solver.assert(variable.eq(&Real::from_int(&Int::from_i64(xy[idx] as i64))));
            }
            &Constraint::Offset(other, (dx, dy)) => {
                let dxy = [dx, dy];
                let other = &variables[other];
                let delta = Real::from_int(&Int::from_i64(dxy[idx] as i64));
                solver.assert(variable.eq(other.add(delta)));
            }
            &Constraint::Between(a, b) => {
                let a = &variables[a];
                let b = &variables[b];
                solver.assert(variable.mul(&Real::from_int(&Int::from_i64(2))).eq(a.add(b)));
            }
        }
    }

    let mut solutions = solver.solutions(&variables[key], false);
    let solution = solutions.next();
    if solutions.next().is_none() {
        return solution.map(|s| s.approx_f64());
    }
    None
}
#[cfg(test)]
mod test {

    use super::*;

    #[test]
    fn first_test() {
        let input = rs_2026_07::static_read("example1.txt");
        let constraints = parse(&input);
        let constraints = filter_unseen(constraints, "SHOVEL");
        let x = solve_for_idx("SHOVEL", 0, &constraints);
        let y = solve_for_idx("SHOVEL", 1, &constraints);
        println!("x: {:?}, y: {:?}", x, y);
    }
}
