use rs_2026_03::*;
use std::collections::HashSet;

fn main() {
    let input = rs_2026_03::static_read("input1.txt");
    let map = parse(&input);
    let coordinates = coordinate_set(&map);
    let max_square_size = map.len().min(map[0].len());

    let mut num_squares = 0;
    for size in 1..=max_square_size {
        for coordinate in &coordinates {
            let (origin_x, origin_y) = *coordinate;
            let directions = [(1, 0), (0, 1), (1, 1)];
            if directions.iter().all(|(dx, dy)| {
                let x = origin_x + dx * size;
                let y = origin_y + dy * size;
                coordinates.contains(&(x, y))
            }) {
                println!(
                    "Found square of size {} at ({}, {})",
                    size, origin_x, origin_y
                );
                num_squares += 1;
            }
        }
    }
    println!("{}", num_squares);
}

fn parse(input: &str) -> Vec<Vec<bool>> {
    input
        .lines()
        .map(|line| line.chars().map(|c| c == '#').collect())
        .collect()
}

fn coordinate_set(map: &Vec<Vec<bool>>) -> HashSet<(usize, usize)> {
    map.iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.iter()
                .enumerate()
                .filter(|(_, val)| **val)
                .map(move |(x, _)| (x, y))
        })
        .collect::<HashSet<(usize, usize)>>()
}

#[cfg(test)]
mod test {

    use super::*;

    #[test]
    fn first_test() {
        let input = rs_2026_03::static_read("example1.txt");
        let map = parse(&input);
        let coordinates = coordinate_set(&map);
        let max_square_size = map.len().min(map[0].len());

        let mut num_squares = 0;
        for size in 1..=max_square_size {
            for coordinate in &coordinates {
                let (origin_x, origin_y) = *coordinate;
                let directions = [(1, 0), (0, 1), (1, 1)];
                if directions.iter().all(|(dx, dy)| {
                    let x = origin_x + dx * size;
                    let y = origin_y + dy * size;
                    coordinates.contains(&(x, y))
                }) {
                    println!(
                        "Found square of size {} at ({}, {})",
                        size, origin_x, origin_y
                    );
                    num_squares += 1;
                }
            }
        }
        println!("{}", num_squares);
        assert_eq!(num_squares, 5);
    }
}
