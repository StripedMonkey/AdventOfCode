use rs_2026_02::*;
#[derive(Debug, PartialEq, Eq, Copy, Clone, PartialOrd, Ord)]
enum Waypoint {
    Red,
    Violet,
    Blue,
    Green,
    Yellow,
    Orange,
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
    let mut waypoints = parse(&input.trim());
    waypoints.sort();
    let mut cycle = parse("roygbv").into_iter().cycle().enumerate();
    cycle.next();
    let mut distance = 0;
    for waypoint in &waypoints {
        let (pos, _) = cycle.find(|(_, wp)| wp == waypoint).unwrap();
        distance = pos
    }
    println!("Distance: {}", distance);
}

#[cfg(test)]
mod test {

    use super::*;

    #[test]
    fn first_test() {
        let mut waypoints = parse("rybryb");
        waypoints.sort();
        println!("{:?}", waypoints);
        let mut cycle = parse("roygbv").into_iter().cycle().enumerate();
        cycle.next();
        let mut distance = 0;
        for waypoint in &waypoints {
            let (pos, _) = cycle.find(|(_, wp)| wp == waypoint).unwrap();
            distance = pos
        }
        assert_eq!(distance, 32);
    }
}
