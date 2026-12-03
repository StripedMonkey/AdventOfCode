use rs_2026_03::*;
use std::collections::HashSet;

fn main() {
    let input = rs_2026_03::static_read("input1.txt");
        let map = parse(&input);
        let coordinates = coordinate_set(&map);
        let max_square_size = map.len().min(map[0].len());

        let mut num_squares = 0;
        for x in 0..max_square_size {
            for y in 0..max_square_size {
                for size in 1..(max_square_size - x).min(max_square_size - y) {
                    for rotation in 0..size {
                        if test_square_exists(&coordinates, &(x, y), size, rotation) {
                            num_squares += 1;
                        }
                    }
                }
            }
        }
    println!("{}", num_squares);
    assert!(num_squares > 638);
}

fn parse(input: &str) -> Vec<Vec<bool>> {
    input
        .lines()
        .filter(|line| !line.is_empty())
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

fn test_square_exists(
    coordinates: &HashSet<(usize, usize)>,
    origin: &(usize, usize),
    size: usize,
    rotation: usize,
) -> bool {
    let (origin_x, origin_y) = *origin;
    let directions = [(0, 0), (1, 0), (1, 1), (0, 1)];
    let offset_directions = [(1, 0), (0, 1), (-1, 0), (0, -1)];
    let coords_to_check = directions
        .iter()
        .zip(offset_directions.iter())
        .filter_map(|(direction, offset)| {
            let (dx, dy) = *direction;
            let (ox, oy) = *offset;
            let x = (origin_x + dx * size) as i32 + ox * rotation as i32;
            let y = (origin_y + dy * size) as i32 + oy * rotation as i32;
            if x < 0 || y < 0 {
                return None;
            }
            Some((x as usize, y as usize))
        })
        .collect::<Vec<(usize, usize)>>();
    if coords_to_check.len() != 4 {
        return false;
    }

    let found = coords_to_check.iter().all(|c| coordinates.contains(c));
    if found {
        println!(
            "Found square at {:?} with size {} and rotation {}",
            origin, size, rotation
        );
        println!("Coords: {:?}", coords_to_check);
    }
    found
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
                for rotation in 0..size {
                    if test_square_exists(&coordinates, coordinate, size, rotation) {
                        num_squares += 1;
                    }
                }
            }
        }

        println!("{}", num_squares);
        assert_eq!(num_squares, 6);
    }

    #[test]
    fn second_test() {
        let input = rs_2026_03::static_read("example2.txt");
        let map = parse(&input);
        let coordinates = coordinate_set(&map);
        let max_square_size = map.len().min(map[0].len());

        let mut num_squares = 0;
        for size in 1..=max_square_size {
            for coordinate in &coordinates {
                for rotation in 0..size {
                    if test_square_exists(&coordinates, coordinate, size, rotation) {
                        num_squares += 1;
                    }
                }
            }
        }

        println!("{}", num_squares);
        assert_eq!(num_squares, 196);
    }

    #[test]
    fn third_test() {
        let input = rs_2026_03::static_read("example3.txt");
        let map = parse(&input);
        let coordinates = coordinate_set(&map);
        let max_square_size = map.len().min(map[0].len());

        let mut num_squares = 0;
        for x in 0..max_square_size {
            for y in 0..max_square_size {
                for size in 1..(max_square_size - x).min(max_square_size - y) {
                    for rotation in 0..size {
                        if test_square_exists(&coordinates, &(x, y), size, rotation) {
                            num_squares += 1;
                        }
                    }
                }
            }
        }
        println!("{}", num_squares);
        assert_eq!(num_squares, 5);
    }
}
