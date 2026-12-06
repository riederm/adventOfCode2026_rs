use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet},
};

type Node = u32;

#[derive(Default)]
struct Graph {
    edges: HashMap<Node, HashSet<Node>>,
}

struct Dijkstra {
    source: Node,
    dist: HashMap<Node, usize>, // distance from start to dist
}

impl Dijkstra {
    fn build(g: &Graph, source: Node) -> Self {
        //prepare
        let mut dist: HashMap<Node, usize> = HashMap::new();
        let mut q = BinaryHeap::new(); //priority queue

        dist.insert(source, 0);
        q.push(Reverse((0, source))); // push source with distance 0 to q

        while let Some(Reverse((distance, next))) = q.pop() {
            for e in g.edges.get(&next).iter().flat_map(|it| it.iter()) {
                let new_len_to_e = distance + 1;
                if new_len_to_e < dist.get(e).copied().unwrap_or(usize::MAX) {
                    dist.insert(*e, new_len_to_e);
                    q.push(Reverse((new_len_to_e, *e)));
                }
            }
        }

        Self { source, dist}
    }

    fn distance_to(&self, target: &Node) -> usize {
        self.dist.get(target).cloned().unwrap_or(usize::MAX)
    }

    fn within_distance(&self, distance: usize) -> HashSet<u32> {
        self.dist
            .iter()
            .filter(|(_, d)| **d <= distance) // or `== len` if you want exactly that distance
            .map(|(n, _)| *n)
            .collect()
    }
}

impl Graph {
    fn add_edges<I: IntoIterator<Item = Node>>(&mut self, id: Node, targets: I) {
        for t in targets {
            self.edges.entry(id).or_default().insert(t);
            self.edges.entry(t).or_default().insert(id);
        }
    }

    fn within(&self, id: Node, len: usize) -> HashSet<Node> {
        fn traverse(this: &Graph, pos: Node, len: usize, nodes: &mut HashSet<Node>) {
            if let Some(neighbors) = this.edges.get(&pos).filter(|_| len > 0) {
                for n in neighbors {
                    // if nodes.insert(*n) {
                    if nodes.insert(*n) {
                        traverse(this, *n, len - 1, nodes);
                    }
                    // }
                }
            }
        }

        let mut nodes = HashSet::new();
        traverse(self, id, len, &mut nodes);
        nodes.remove(&id);
        nodes
    }
}

fn parse(input: &str) -> Graph {
    let mut g = Graph::default();
    for l in input.lines().filter(|it| !it.trim().is_empty()) {
        let (from, targets) = l.split_once("-").unwrap();
        let targets = targets.split(",").map(|it| it.parse::<u32>().unwrap());
        let from = from.parse().unwrap();

        g.add_edges(from, targets);
    }
    g
}

fn collect_positions_with_distance(pos1: (i32, i32), dist: usize) -> HashSet<(i32, i32)> {
    let mut candidates = HashSet::new();
    let dist = dist as i32;
    for x in -dist..=dist {
        // for y in -distance..=distance {
        let y1 = pos1.1 + (dist - x.abs());
        let y2 = pos1.1 - (dist - x.abs());

        candidates.insert((pos1.0 + x, y1));
        candidates.insert((pos1.0 + x, y2));
    }
    candidates
}

fn print_grid(points: &[(i32, i32)], borders: &[&HashSet<(i32, i32)>]) {
    let (min_x, min_y) = borders
        .iter()
        .flat_map(|it| it.iter())
        .fold(points[0], |(x1, y1), (x2, y2)| (x1.min(*x2), y1.min(*y2)));

    let (max_x, max_y) = borders
        .iter()
        .flat_map(|it| it.iter())
        .fold(points[0], |(x1, y1), (x2, y2)| (x1.max(*x2), y1.max(*y2)));

    dbg!((min_x, min_y));
    dbg!((max_x, max_y));

    for y in min_y..=max_y {
        for x in min_x..=max_x {
            if points.iter().any(|p| p == &(x, y)) {
                print!("#");
            } else {
                let count = borders.iter().filter(|it| it.contains(&(x, y))).count();

                match count {
                    0 => print!("."),
                    c => print!("{c}"),
                }
            }
        }
        println!()
    }
}

#[cfg(test)]
mod tests {
    use iter_tools::Itertools;

use super::*;
    use core::panic;

    #[test]
    fn part1() {
        let mut solution = None;
        let g = parse(include_str!("input.txt"));
        let all_corners = g
            .edges
            .iter()
            .filter(|(_, edges)| edges.len() == 2)
            .map(|(n, _)| Dijkstra::build(&g, *n))
            .collect_vec();

        for n in g.edges.keys() {
            // see if the distance from all corners to the node is the same?
            let mut corners = all_corners.iter();

            let first = corners.next().unwrap().distance_to(n);
            if corners.all(|it| it.distance_to(n) == first) {
                solution = Some(*n);
            }
        }

        assert_eq!(solution, Some(1657));
    }

    #[test]
    fn part2() {
        let g = parse(include_str!("input.txt"));

        let (d1, pos1) = (Dijkstra::build(&g, 1), (47, 30));
        let (d2, pos2) = (Dijkstra::build(&g, 2), (29, 59));
        let (d3, pos3) = (Dijkstra::build(&g, 3), (56, 35));

        let target = 2026;

        // find set of possible coordinates
        let distance_positions_1 =
            collect_positions_with_distance(pos1, d1.distance_to(&target));
        let distance_positions_2 =
            collect_positions_with_distance(pos2, d2.distance_to(&target));
        let distance_positions_3 =
            collect_positions_with_distance(pos3, d3.distance_to(&target));
        let mut possible_positions = distance_positions_1
            .iter()
            .filter(|it| distance_positions_2.contains(it) && distance_positions_3.contains(it))
            .sorted()
            .collect_vec();

        // find set of possible Node-ids (target should be part of this list!)
        let (within1, within2, within3) = (
            d1.within_distance(d1.distance_to(&target)),
            d2.within_distance(d2.distance_to(&target)),
            d3.within_distance(d3.distance_to(&target)),
        );
        let mut possible_ids = within1
            .iter()
            .filter(|it| within2.contains(it) && within3.contains(it))
            .collect::<HashSet<_>>();


        let mut solution = None;
        // possible_ids/positions is a diagonal
        // positions can be sored normally, in the ID set we can find the two most outer points
        //   by checking the neighbours.
        // now lets pale the two sets in parallel from the outside in, in pairs.
        // we get two IDs and two positions
        // if the target is one of the two IDs, it must be one of the two positions (must try both)
        while !possible_ids.is_empty() {
            let outer_most = possible_ids
                .iter()
                .filter(|id| {
                    // neighbors of id, that are also candidates
                    let neighbors_from_candidates = g
                        .within(***id, 2)
                        .iter()
                        .filter(|it| possible_ids.contains(*it))
                        .count();

                    neighbors_from_candidates <= 1  // get candidates that only have one neighbor
                })
                .cloned()
                .collect_vec();

            // possible positions is already sorted
            let (a, b) = (
                possible_positions.first().unwrap(),
                possible_positions.last().unwrap(),
            );

            if outer_most.contains(&&target) {
                solution = Some((**a,**b));
                break;
            }

            //remove the outer layer from both sets
            possible_ids.retain(|it| !outer_most.contains(it));
            possible_positions.remove(0);
            possible_positions.pop();
        }

        let (a,b) = solution.unwrap();
        assert_eq!(((30,40), (46,56)), (a, b))

    }
}
