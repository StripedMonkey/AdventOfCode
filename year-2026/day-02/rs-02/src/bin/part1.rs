use rs_2026_02::*;

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

fn parse(input: &str) -> Vec<Waypoint> {
    input
        .chars()
        .map(|c| match c {
            'r' => Waypoint::Red,
            'o' => Waypoint::Orange,
            'y' => Waypoint::Yellow,
            'g' => Waypoint::Green,
            'b' => Waypoint::Blue,
            'v' => Waypoint::Violet,
            _ => panic!("Unknown waypoint color!"),
        })
        .collect()
}

fn main() {
    let input = rs_2026_02::static_read("input1.txt");
    let waypoints = parse(&input.trim());
    let mut cycle = parse("roygbv").into_iter().cycle().enumerate();
    cycle.next();
    let mut distance = 0;
    for waypoint in &waypoints {
        let (pos, _) = cycle.find(|(_, wp)| wp == waypoint).unwrap();
        distance = pos
    }
    assert!(distance > 2155, "{distance}");
    assert!(distance < 4984, "{distance}");
    assert!(distance != 3963, "{distance}");
    println!("Total distance traveled: {}", distance);
}

#[cfg(test)]
mod test {

    use super::*;

    #[test]
    fn first_test() {
        let waypoints = parse("obbvb");
        let input = parse("roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv");
        let mut cycle = input.iter().cycle().enumerate();
        cycle.next();

        let mut distance = 0;
        for waypoint in &waypoints {
            let (pos, _) = cycle.find(|(_, &wp)| wp == *waypoint).unwrap();
            distance = pos
        }
        assert_eq!(distance, 16);
    }

    #[test]
    fn second_test() {
        let waypoints = parse("roygbv");
        let mut cycle = parse("roygbv").into_iter().cycle().enumerate();
        cycle.next();
        let mut distance = 0;
        for waypoint in &waypoints {
            let (pos, _) = cycle.find(|(_, wp)| wp == waypoint).unwrap();
            println!("Found waypoint: {:?} at position: {}", waypoint, pos);
            distance = pos
        }
        assert_eq!(distance, 11);
    }

    #[test]
    fn third_test() {
        let waypoints = parse("vbgyor");
        let mut cycle = parse("roygbv").into_iter().cycle().enumerate();
        cycle.next();
        let mut distance = 0;
        for waypoint in &waypoints {
            let (pos, _) = cycle.find(|(_, wp)| wp == waypoint).unwrap();
            distance = pos
        }
        assert_eq!(distance, 30);
    }

    #[test]
    fn fourth_test() {
        let waypoints = parse("vvvvvv");
        let mut cycle = parse("roygbv").into_iter().cycle().enumerate();
        cycle.next();
        let mut distance = 0;
        for waypoint in &waypoints {
            let (pos, _) = cycle.find(|(_, wp)| wp == waypoint).unwrap();
            distance = pos
        }
        assert_eq!(distance, 35);
    }
}
