use std::{collections::HashSet, iter::repeat_n};

use itertools::Itertools as _;
use nom::{
    IResult, Parser as _,
    branch::alt,
    bytes::complete::tag,
    character::complete::{char, digit1},
    combinator::map,
    sequence::{delimited, preceded, separated_pair},
};
use rs_2026_05::*;

fn main() {
    let input = rs_2026_05::static_read("input1.txt");
        let buttons = parse(input);
        let reachable = pathfinding::directed::dijkstra::dijkstra_all(&0,|current| {
            let mut successors = Vec::new();
            for button in &buttons {
                let next = button.apply(*current);
                if next.to_string().len() > 4 {
                    continue;
                }
                successors.push((next, 1));
            }
            successors
        }).iter().map(|(k, _)| *k).collect::<HashSet<_>>();
    println!("{}",reachable.iter().sum::<i32>());
}

#[derive(Debug,Copy, Clone, PartialEq, Eq)]
enum Button {
    Append { val: i32 },
    Multiply { val: i32 },
    Divide { val: i32 },
    Replace { from: char, to: char },
    Octal,
    Backspace,
}

impl Button {
    fn apply(&self, value: i32) -> i32 {
        match self {
            Button::Append { val } => (value*10) + val,
            Button::Multiply { val } => value * val,
            Button::Divide { val } => value / val,
            Button::Replace { from, to } => {
                let mut result = value.to_string();
                result = result
                    .chars()
                    .map(|c| if c == *from { *to } else { c })
                    .collect();
                result.parse().unwrap()
            }
            Button::Octal => {
                let octal_str = format!("{:o}", value);
                octal_str.parse().unwrap()
            }
            Button::Backspace => value / 10,
        }
    }
}

fn parse_button(input: &str) -> IResult<&str, Button> {
    // [digit], [*digit], [/digit], [from->to], [oct], [bksp]

    delimited(
        char('['),
        alt((
            map(tag("bksp"), |_| Button::Backspace),
            map(tag("oct"), |_| Button::Octal),
            map(preceded(char('*'), digit1), |d: &str| Button::Multiply {
                val: d.parse().unwrap(),
            }),
            map(preceded(char('/'), digit1), |d: &str| Button::Divide {
                val: d.parse().unwrap(),
            }),
            map(
                separated_pair(digit1, tag("->"), digit1),
                |(from, to): (&str, &str)| Button::Replace {
                    from: from.chars().next().unwrap(),
                    to: to.chars().next().unwrap(),
                },
            ),
            map(digit1, |d: &str| Button::Append {
                val: d.parse().unwrap(),
            }),
        )),
        char(']'),
    )
    .parse(input)
}

fn parse(input: &str) -> Vec<Button> {
    input
        .lines()
        .flat_map(|line| line.split(" "))
        .map(|s| parse_button(s).unwrap().1)
        .collect()
}

#[cfg(test)]
mod test {

    use std::{collections::HashSet, iter::repeat_n};

    use itertools::Itertools;

    use super::*;

    #[test]
    fn first_test() {
        let input = rs_2026_05::static_read("example1.txt");
        let buttons = parse(input);
        let reachable = pathfinding::directed::dijkstra::dijkstra_all(&0,|current| {
            let mut successors = Vec::new();
            for button in &buttons {
                let next = button.apply(*current);
                if next.to_string().len() > 4 {
                    continue;
                }
                successors.push((next, 1));
            }
            successors
        }).iter().map(|(k, _)| *k).collect::<HashSet<_>>();
        assert_eq!(reachable.iter().sum::<i32>(), 35332647)
    }

    #[test]
    fn check_longest() {
        let input = rs_2026_05::static_read("example1.txt");
        let buttons = parse(input);
        let reachable = pathfinding::directed::dijkstra::dijkstra_all(&0,|current| {
            let mut successors = Vec::new();
            for button in &buttons {
                let next = button.apply(*current);
                if next.to_string().len() > 4 {
                    continue;
                }
                successors.push((next, 1));
            }
            successors
        }).into_iter().map(|(v, (_parent, cost))| (v, cost)).unique_by(|(v,_c)| *v).max_by_key(|(_v, cost)| *cost);
        println!("{:?}", reachable);
    }
}
