use std::{
    collections::{HashMap, HashSet},
    ops::RangeInclusive,
};

use pathfinding::directed::dijkstra::dijkstra_all;

use rs_2026_06::*;

type Graph = HashMap<usize, HashSet<usize>>;
type DistanceTable = HashMap<usize, usize>;

fn main() {
    let input = rs_2026_06::static_read("input1.txt");
    let graph = parse(&input).expect("Parse Failed");
    let anchors = vec![(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
    let anchors = Anchors::new(&graph, &anchors);
    let vertex_to_find = 2026;
    let pos = find_position(&graph, &anchors, vertex_to_find);
    println!("Position of vertex {}: {:?}", vertex_to_find, pos);
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct Point(usize, usize);

impl Point {
    fn manhattan(self, other: Self) -> usize {
        self.0.abs_diff(other.0) + self.1.abs_diff(other.1)
    }

    /// The lattice points one unit step away that remain in the first
    /// quadrant (non-negative coordinates).
    fn steps(self) -> impl Iterator<Item = Self> {
        let Self(x, y) = self;
        [(0, 1), (1, 0), (0, -1), (-1, 0)]
            .into_iter()
            .filter_map(move |(dx, dy)| {
                // a negative coordinate simply isn't a usize:
                // bounds check and cast in one step
                let x = usize::try_from(x as isize + dx).ok()?;
                let y = usize::try_from(y as isize + dy).ok()?;
                Some(Self(x, y))
            })
    }
}

fn parse(input: &str) -> Option<Graph> {
    let mut graph: Graph = HashMap::new();
    for line in input.lines().filter(|line| !line.is_empty()) {
        let (vertex, neighbors) = line.split_once('-')?;
        let vertex = vertex.parse::<usize>().ok()?;
        let neighbors: HashSet<usize> = neighbors
            .split(',')
            .map(|text| text.parse::<usize>().ok())
            .collect::<Option<HashSet<usize>>>()?;
        graph.entry(vertex).or_default().extend(&neighbors);
        for &neighbor in &neighbors {
            graph.entry(neighbor).or_default().insert(vertex);
        }
    }
    Some(graph)
}

/// A vertex whose position is known, with its graph distances to every
/// vertex computed once.
struct Anchor {
    vertex: usize,
    point: Point,
    distance_table: DistanceTable,
}

impl Anchor {
    fn new(graph: &Graph, vertex: usize, point: Point) -> Self {
        Self {
            vertex,
            point,
            distance_table: distance_table_from(graph, vertex),
        }
    }

    /// Graph distance from the anchor's vertex to `vertex`.
    fn distance_to(&self, vertex: usize) -> usize {
        self.distance_table
            .get(&vertex)
            .copied()
            .expect("vertex unreachable from anchor")
    }
}

struct Anchors {
    anchors: Vec<Anchor>,
}

impl Anchors {
    fn new(graph: &Graph, anchors: &[(usize, (usize, usize))]) -> Self {
        Self {
            anchors: anchors
                .iter()
                .map(|&(vertex, (x, y))| Anchor::new(graph, vertex, Point(x, y)))
                .collect(),
        }
    }

    fn scan_bounds(&self) -> (RangeInclusive<usize>, RangeInclusive<usize>) {
        let (mut low_x, mut low_y) = (0, 0);
        let (mut high_x, mut high_y) = (usize::MAX, usize::MAX);
        for anchor in &self.anchors {
            let max_distance = anchor
                .distance_table
                .values()
                .copied()
                .max()
                .expect("empty distance table");
            let Point(anchor_x, anchor_y) = anchor.point;
            low_x = low_x.max(anchor_x.saturating_sub(max_distance));
            low_y = low_y.max(anchor_y.saturating_sub(max_distance));
            high_x = high_x.min(anchor_x + max_distance);
            high_y = high_y.min(anchor_y + max_distance);
        }
        (low_x..=high_x, low_y..=high_y)
    }

    /// Whether `point` is at the same Manhattan distance from each anchor as
    /// the graph distance from that anchor's vertex to `vertex`.
    fn position_matches(&self, point: Point, vertex: usize) -> bool {
        self.anchors
            .iter()
            .all(|anchor| point.manhattan(anchor.point) == anchor.distance_to(vertex))
    }
}

fn distance_table_from(graph: &Graph, start: usize) -> DistanceTable {
    let mut table: DistanceTable = dijkstra_all(&start, |vertex| {
        graph
            .get(vertex)
            .map(|neighbors| neighbors.iter().map(|&next| (next, 1)).collect::<Vec<_>>())
            .unwrap_or_default()
    })
    .into_iter()
    .map(|(vertex, (_, distance))| (vertex, distance))
    .collect();
    table.insert(start, 0); // dijkstra_all omits the start vertex
    table
}

fn place_vertices(graph: &Graph, anchors: &Anchors) -> HashMap<usize, Point> {
    let mut positions: HashMap<usize, Point> = anchors
        .anchors
        .iter()
        .map(|anchor| (anchor.vertex, anchor.point))
        .collect();
    let mut taken: HashSet<Point> = positions.values().copied().collect();
    let mut queue: Vec<usize> = positions.keys().copied().collect();

    while let Some(vertex) = queue.pop() {
        let Some(&vertex_point) = positions.get(&vertex) else {
            continue;
        };
        let Some(neighbors) = graph.get(&vertex) else {
            continue;
        };
        for &neighbor in neighbors {
            if positions.contains_key(&neighbor) {
                continue;
            }
            let candidates: Vec<Point> = vertex_point
                .steps()
                .filter(|point| !taken.contains(point))
                .filter(|point| anchors.position_matches(*point, neighbor))
                .collect();
            if let &[only] = candidates.as_slice() {
                positions.insert(neighbor, only);
                taken.insert(only);
                queue.push(neighbor);
            }
        }
    }
    positions
}

/// Position of `target`, or an error explaining why it can't be determined.
fn find_position(graph: &Graph, anchors: &Anchors, target: usize) -> Point {
    let positions = place_vertices(graph, anchors);

    // Anchor distances alone leave several candidates (here: 15 points on a
    // diagonal). Keep only those one unit step from EVERY placed neighbor.
    let (xs, ys) = anchors.scan_bounds();
    let consistent: Vec<Point> = xs
        .flat_map(|x| ys.clone().map(move |y| Point(x, y)))
        .filter(|point| anchors.position_matches(*point, target))
        .filter(|point| {
            graph[&target].iter().all(|neighbor| {
                positions
                    .get(neighbor)
                    .is_none_or(|placed| point.manhattan(*placed) == 1)
            })
        })
        .collect();

    let &[pos] = consistent.as_slice() else {
        panic!(
            "Expected exactly one consistent position, found: {:?}",
            consistent
        );
    };
    pos
}

#[cfg(test)]
mod test {

    use super::*;

    #[test]
    fn first_test() {
        let input = rs_2026_06::static_read("example1.txt");
        let graph = parse(&input).expect("Parse Failed");
        let known_positions = vec![(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];
        let (vertex, (px, py)) = (7, (12, 22));
        let anchors = Anchors::new(&graph, &known_positions);
        let position = find_position(&graph, &anchors, vertex);
        assert_eq!(position, Point(px, py));
    }
}
