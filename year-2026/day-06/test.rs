//! Find the grid position of a target vertex.
//!
//! The puzzle: a graph is laid out on an integer grid such that
//!   * every graph edge connects two points exactly one unit step apart, and
//!   * the Manhattan distance between two vertices' positions equals their
//!     graph distance. The code verifies this for the three known vertices;
//!     for every other vertex it assumes it.
//!
//! A few (vertex, position) pairs are given as anchors: vertices whose
//! grid position is known. Trilateration with the anchors alone is
//! ambiguous: many vertices share the same distances to the anchors, and
//! many lattice points share those distances too. Here 15 vertices and 15
//! points are mutually indistinguishable by anchor distances, and they lie
//! on a diagonal.
//!
//! The disambiguator is the grid structure itself. Propagate placements
//! outward from the anchors, one unit step per edge, giving every vertex its
//! own cell. Then keep only the candidate positions that sit exactly one unit
//! step from *every* already-placed neighbour of the target.

use std::collections::{HashMap, HashSet, VecDeque};
use std::ops::RangeInclusive;

use pathfinding::directed::dijkstra::dijkstra_all;

type Graph = HashMap<usize, HashSet<usize>>;
type DistanceTable = HashMap<usize, usize>;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct Point(usize, usize);

impl Point {
    const STEPS: [(isize, isize); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];

    fn manhattan(self, other: Self) -> usize {
        self.0.abs_diff(other.0) + self.1.abs_diff(other.1)
    }

    /// The lattice points one unit step away that remain in the first
    /// quadrant (non-negative coordinates).
    fn steps(self) -> impl Iterator<Item = Self> {
        let Self(x, y) = self;
        Self::STEPS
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

/// All anchors, each with its distance table computed once.
struct Anchors {
    anchors: Vec<Anchor>,
}

impl Anchors {
    fn new(graph: &Graph, anchors: &[(usize, Point)]) -> Self {
        Self {
            anchors: anchors
                .iter()
                .map(|&(vertex, point)| Anchor::new(graph, vertex, point))
                .collect(),
        }
    }

    /// Inclusive coordinate ranges that contain every vertex position.
    /// A position sits at Manhattan distance `d` from an anchor, where `d`
    /// equals the two vertices' graph distance. No graph distance from a
    /// anchor exceeds the maximum of that anchor's distance table. Every
    /// position must therefore fall inside each anchor's diamond, and
    /// intersecting the diamonds' bounding boxes gives the tightest scan
    /// range the anchors can prove.
    fn scan_bounds(&self) -> (RangeInclusive<usize>, RangeInclusive<usize>) {
        let (mut low_x, mut low_y) = (0, 0);
        let (mut high_x, mut high_y) = (usize::MAX, usize::MAX);
        for anchor in &self.anchors {
            let max_distance =
                anchor.distance_table.values().copied().max().expect("empty distance table");
            low_x = low_x.max(anchor.point.0.saturating_sub(max_distance));
            low_y = low_y.max(anchor.point.1.saturating_sub(max_distance));
            high_x = high_x.min(anchor.point.0 + max_distance);
            high_y = high_y.min(anchor.point.1 + max_distance);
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

    /// Index the graph by distances to the anchors, using already-computed
    /// tables.
    fn distance_index(&self, graph: &Graph) -> DistanceIndex {
        let mut by_distances: HashMap<Vec<usize>, Vec<usize>> = HashMap::new();
        for &vertex in graph.keys() {
            let distances: Vec<usize> = self
                .anchors
                .iter()
                .map(|anchor| anchor.distance_to(vertex))
                .collect();
            by_distances.entry(distances).or_default().push(vertex);
        }
        for vertices in by_distances.values_mut() {
            vertices.sort(); // deterministic, independent of HashMap order
        }
        DistanceIndex {
            anchor_points: self.anchors.iter().map(|anchor| anchor.point).collect(),
            by_distances,
        }
    }
}

fn distance_table_from(graph: &Graph, start: usize) -> DistanceTable {
    let mut table: DistanceTable = dijkstra_all(&start, |vertex| {
        graph
            .get(vertex)
            .map(|neighbours| neighbours.iter().map(|&next| (next, 1)).collect::<Vec<_>>())
            .unwrap_or_default()
    })
    .into_iter()
    .map(|(vertex, (_, distance))| (vertex, distance))
    .collect();
    table.insert(start, 0); // dijkstra_all omits the start vertex
    table
}

/// Reconstruct grid positions by propagating placements outward from the
/// anchors, one unit step per edge.
///
/// Invariant: every vertex placed here has its true position. A placement
/// happens only when exactly one candidate survives three filters:
///   * the candidate is one unit step from an already-placed vertex,
///   * the candidate matches the vertex's distance to every anchor, and
///   * no other vertex already occupies the candidate.
///
/// The true position of the vertex always survives all three filters.
fn place_vertices(graph: &Graph, anchors: &Anchors) -> HashMap<usize, Point> {
    let mut positions: HashMap<usize, Point> = anchors
        .anchors
        .iter()
        .map(|anchor| (anchor.vertex, anchor.point))
        .collect();
    let mut taken: HashSet<Point> = positions.values().copied().collect();
    let mut queue: VecDeque<usize> = positions.keys().copied().collect();

    while let Some(vertex) = queue.pop_front() {
        let vertex_point = positions[&vertex]; // placed by us or an anchor
        for &neighbour in &graph[&vertex] {
            if positions.contains_key(&neighbour) {
                continue;
            }
            let candidates: Vec<Point> = vertex_point
                .steps()
                .filter(|point| !taken.contains(point))
                .filter(|point| anchors.position_matches(*point, neighbour))
                .collect();
            if let &[only] = candidates.as_slice() {
                positions.insert(neighbour, only);
                taken.insert(only);
                queue.push_back(neighbour);
            }
        }
    }
    positions
}

/// Position of `target`, or an error explaining why it can't be determined.
fn find_position(graph: &Graph, anchors: &Anchors, target: usize) -> Result<Point, String> {
    let positions = place_vertices(graph, anchors);

    // Anchor distances alone leave several candidates (here: 15 points on a
    // diagonal). Keep only those one unit step from EVERY placed neighbour.
    let (xs, ys) = anchors.scan_bounds();
    let consistent: Vec<Point> = xs
        .flat_map(|x| ys.clone().map(move |y| Point(x, y)))
        .filter(|point| anchors.position_matches(*point, target))
        .filter(|point| {
            graph[&target].iter().all(|neighbour| {
                positions
                    .get(neighbour)
                    .is_none_or(|placed| point.manhattan(*placed) == 1)
            })
        })
        .collect();

    match consistent.as_slice() {
        &[only] => Ok(only),
        [] => Err("no position consistent with the placed neighbours".to_string()),
        many => Err(format!("{} ambiguous candidates: {many:?}", many.len())),
    }
}

/// Invert the reconstructed layout: position -> vertex. O(1) lookups.
fn position_index(positions: &HashMap<usize, Point>) -> HashMap<Point, usize> {
    positions.iter().map(|(&vertex, &point)| (point, vertex)).collect()
}

/// Vertices indexed by their distances to the anchors. Looks up every vertex
/// a point's distances admit — ambiguity is reported, never resolved by
/// iteration order.
struct DistanceIndex {
    anchor_points: Vec<Point>,
    by_distances: HashMap<Vec<usize>, Vec<usize>>,
}

impl DistanceIndex {
    /// Every vertex whose graph distance to each anchor equals `point`'s
    /// Manhattan distance to that anchor. An empty slice means no match.
    /// More than one vertex means the anchors cannot distinguish them.
    fn vertices_at(&self, point: Point) -> &[usize] {
        let distances: Vec<usize> = self
            .anchor_points
            .iter()
            .map(|&anchor_point| point.manhattan(anchor_point))
            .collect();
        self.by_distances.get(&distances).map_or(&[], Vec::as_slice)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solves_both_inputs() {
        for (file, anchors, target, expected) in [
            (
                "example1.txt",
                vec![(1, Point(11, 20)), (2, Point(10, 22)), (3, Point(12, 20))],
                7,
                Point(12, 22),
            ),
            (
                "input1.txt",
                vec![(1, Point(47, 30)), (2, Point(29, 59)), (3, Point(56, 35))],
                2026,
                Point(35, 51),
            ),
        ] {
            let graph = parse(&std::fs::read_to_string(file).unwrap());
            let anchors = Anchors::new(&graph, &anchors);

            // Direct answer.
            assert_eq!(find_position(&graph, &anchors, target).unwrap(), expected);

            // Inverted layout answers the same question in O(1), and every
            // placed vertex round-trips through it.
            let positions = place_vertices(&graph, &anchors);
            let index = position_index(&positions);
            assert_eq!(index.get(&expected), Some(&target));
            for (&vertex, &point) in &positions {
                assert_eq!(index.get(&point), Some(&vertex), "lost vertex {vertex}");
            }

            // Anchor-distance lookup reports the ambiguity the layout resolves.
            let index = anchors.distance_index(&graph);
            let vertices = index.vertices_at(expected);
            println!("{file}: {} vertices match the anchor distances of {expected:?}", vertices.len());
            assert!(vertices.contains(&target));

            // The derived scan bounds must contain every placed position.
            let (xs, ys) = anchors.scan_bounds();
            println!("{file}: scan bounds x {xs:?}, y {ys:?}");
            for &point in positions.values() {
                assert!(xs.contains(&point.0) && ys.contains(&point.1));
            }
        }
    }
}

fn main() {
    let path = std::env::args().nth(1).expect("usage: solution <input-file>");
    let input = std::fs::read_to_string(&path).unwrap();
    let graph = parse(&input);

    let (anchors, target) = match path.as_str() {
        "example1.txt" => (
            vec![(1, Point(11, 20)), (2, Point(10, 22)), (3, Point(12, 20))],
            7,
        ),
        _ => (
            vec![(1, Point(47, 30)), (2, Point(29, 59)), (3, Point(56, 35))],
            2026,
        ),
    };

    let anchors = Anchors::new(&graph, &anchors);
    match find_position(&graph, &anchors, target) {
        Ok(point) => {
            println!("vertex {target} is at {point:?}");
            // The alternative lookups, for comparison:
            let index = position_index(&place_vertices(&graph, &anchors));
            println!("layout index: vertex at {point:?} is {:?}", index.get(&point));
            println!(
                "vertices matching the anchor distances of {point:?}: {:?}",
                anchors.distance_index(&graph).vertices_at(point)
            );
        }
        Err(error) => println!("error: {error}"),
    }
}