use std::iter::repeat_n;

use itertools::{Itertools as _, Permutations};
use rs_2026_04::*;
use std::collections::HashMap;

fn main() {
    let input = rs_2026_04::static_read("input1.txt");
    let barcodes = parse(&input);

    let mut instruction_count = 0;
    for barcode in barcodes {
        instruction_count += min_instructions(barcode).len();
    }
    println!("{instruction_count}")
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

fn parse(input: &str) -> Vec<Vec<Option<Color>>> {
    input
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    'r' => Some(Color::Red),
                    'o' => Some(Color::Orange),
                    'y' => Some(Color::Yellow),
                    'g' => Some(Color::Green),
                    'b' => Some(Color::Blue),
                    'v' => Some(Color::Violet),
                    _ => None,
                })
                .collect_vec()
        })
        .fold(vec![vec![]], |mut acc, i| {
            acc[0].extend(i);
            acc
        })
}

fn parse_barcode(input: &str) -> Vec<Option<Color>> {
    input
        .chars()
        .map(|c| match c {
            'r' => Some(Color::Red),
            'o' => Some(Color::Orange),
            'y' => Some(Color::Yellow),
            'g' => Some(Color::Green),
            'b' => Some(Color::Blue),
            'v' => Some(Color::Violet),
            _ => None,
        })
        .collect()
}

fn sequence_matches(barcode: &[Option<Color>], sequence: &mut [Option<Color>]) -> bool {
    if sequence.len() == 0 {
        return false;
    }
    for (i, color) in barcode.iter().enumerate() {
        // R???GB
        // R
        if let Some(seq_color) = sequence.get_mut(i % sequence.len()) {
            match (color, seq_color) {
                (Some(c), seq_color @ None) => *seq_color = Some(*c),
                (None, Some(_)) => {}
                (Some(a), Some(b)) => {
                    if a != b {
                        return false;
                    }
                }
                (None, None) => {}
            }
        }
    }
    true
}

fn min_instructions(barcode: Vec<Option<Color>>) -> Vec<Option<Color>> {
    let mut sequence = Vec::new();
    loop {
        let mut matched_sequence = sequence.clone();
        if sequence_matches(&barcode, &mut matched_sequence) {
            return matched_sequence;
        }
        sequence.push(*barcode.get(sequence.len()).unwrap())
    }
    todo!()
}

#[cfg(test)]
mod test {

    use super::*;

    #[test]
    fn first_test() {
        let input = "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";
        let barcodes = parse(&input);

        let mut instruction_count = 0;
        for barcode in barcodes {
            instruction_count += min_instructions(barcode).len();
        }
        assert_eq!(instruction_count, 16);
    }
}
