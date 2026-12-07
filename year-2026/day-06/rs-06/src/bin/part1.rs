use std::collections::{HashMap, HashSet};

use itertools::Itertools;
use rs_2026_06::*;

type Graph = HashMap<usize, HashSet<usize>>;

fn main() {
    let input = rs_2026_06::static_read("input1.txt");
    let graph = parse(&input).expect("Parse Failed");
    let costs = graph
        .keys()
        .map(|&start| longest_distance(&graph, start))
        .collect_vec();
    let lowest_cost = costs
        .iter()
        .min_by_key(|(_vertex, distance)| distance)
        .unwrap()
        .0;
    println!("{lowest_cost:?}");
}

fn parse(input: &str) -> Option<Graph> {
    let mut graph: Graph = HashMap::new();
    for line in input.lines().filter(|line| !line.is_empty()) {
        let (vertex, neighbours) = line.split_once('-')?;
        let vertex = vertex.parse::<usize>().ok()?;
        let neighbours: HashSet<usize> = neighbours
            .split(',')
            .map(|text| text.parse::<usize>().ok())
            .collect::<Option<HashSet<usize>>>()?;
        graph.entry(vertex).or_default().extend(&neighbours);
        for &neighbour in &neighbours {
            graph.entry(neighbour).or_default().insert(vertex);
        }
    }
    Some(graph)
}

fn longest_distance(graph: &HashMap<usize, HashSet<usize>>, start: usize) -> (usize, i32) {
    let distances = pathfinding::directed::dijkstra::dijkstra_all(&start, |c| {
        graph
            .get(c)
            .map(|s| s.iter().map(|&n| (n, 1)).collect_vec())
            .unwrap_or_default()
    });
    distances
        .values()
        .max_by_key(|(_vertex, cost)| cost)
        .map(|&(_parent, cost)| (start, cost))
        .unwrap()
}

#[cfg(test)]
mod test {

    use super::*;

    #[test]
    fn first_test() {
        let input = rs_2026_06::static_read("example1.txt");
        let graph = parse(&input).expect("Parse Failed");
        let costs = graph
            .keys()
            .map(|&start| longest_distance(&graph, start))
            .collect_vec();
        let lowest_cost = costs
            .iter()
            .min_by_key(|(_vertex, distance)| distance)
            .unwrap()
            .0;
        println!("{lowest_cost:?}");
        println!("{graph:?}");
        println!("{costs:?}");
        assert_eq!(lowest_cost, 6);
    }
}
