use std::collections::{HashMap, VecDeque};
use std::fmt::Display;

use crate::common::MrWolf;

pub struct Solver;

type Graph = HashMap<i32, Vec<i32>>;

impl MrWolf for Solver {
    fn solve_part1(input: &str) -> impl Display {
        let graph = Self::parse(input);
        let corners = Self::find_corners(&graph);
        let distances: HashMap<i32, HashMap<i32, i32>> = corners
            .iter()
            .map(|&corner| (corner, Self::find_distances(corner, &graph)))
            .collect();

        graph
            .keys()
            .copied()
            .find(|node| {
                let first = distances[&corners[0]][node];
                corners
                    .iter()
                    .all(|corner| distances[corner][node] == first)
            })
            .unwrap()
    }

    // not too happy with this but it works. made the assumption that the grid is
    // filled with 1x1 sqaures and it works
    fn solve_part2(input: &str) -> impl Display {
        let graph = Self::parse(input);

        const COORD_1: (i32, i32) = (47, 30);
        const COORD_2: (i32, i32) = (29, 59);
        const COORD_3: (i32, i32) = (56, 35);

        let known = [(1, COORD_1), (2, COORD_2), (3, COORD_3)];
        let (x, y) = Self::locate(&graph, known, 2026);

        format!("{x},{y}")
    }
}

impl Solver {
    fn parse(input: &str) -> Graph {
        let mut graph: Graph = HashMap::new();

        for line in input.lines() {
            let (source, targets) = line.split_once('-').unwrap();

            let source: i32 = source.parse().unwrap();

            for target in targets.split(',') {
                let target: i32 = target.parse().unwrap();
                graph.entry(source).or_default().push(target);
                graph.entry(target).or_default().push(source);
            }
        }

        graph
    }

    fn find_corners(graph: &Graph) -> Vec<i32> {
        graph
            .iter()
            .filter(|(_, neighbours)| neighbours.len() == 2)
            .map(|(&node, _)| node)
            .collect()
    }

    fn find_distances(origin: i32, graph: &Graph) -> HashMap<i32, i32> {
        let mut result = HashMap::new();
        let mut queue = VecDeque::from([(origin, 0)]);

        while !queue.is_empty() {
            let (node, distance) = queue.pop_front().unwrap();
            if result.contains_key(&node) {
                continue;
            }
            result.insert(node, distance);
            for &neighbour in &graph[&node] {
                queue.push_back((neighbour, distance + 1));
            }
        }

        result
    }

    fn locate(graph: &Graph, known: [(i32, (i32, i32)); 3], target: i32) -> (i32, i32) {
        let positions = Self::grid_positions(graph);
        let (target_column, target_row) = positions[&target];

        for orientation in 0..8 {
            let guesses: Vec<(i32, i32)> = known
                .iter()
                .map(|&(light, (x, y))| {
                    let (column, row) = positions[&light];
                    let offset = (column - target_column, row - target_row);
                    let (dx, dy) = Self::turn(offset, orientation);
                    (x - dx, y - dy)
                })
                .collect();

            if guesses.iter().all(|&guess| guess == guesses[0]) {
                return guesses[0];
            }
        }

        panic!("No orientation fits the known lights");
    }

    fn grid_positions(graph: &Graph) -> HashMap<i32, (i32, i32)> {
        let corners = Self::find_corners(graph);

        let a = corners[0];
        let from_a = Self::find_distances(a, graph);
        let b = corners[1..]
            .iter()
            .copied()
            .min_by_key(|corner| from_a[corner])
            .unwrap();
        let from_b = Self::find_distances(b, graph);
        let a_to_b = from_a[&b];

        let mut positions = HashMap::new();
        for &node in graph.keys() {
            let da = from_a[&node];
            let db = from_b[&node];
            let column = (da - db + a_to_b) / 2;
            let row = (da + db - a_to_b) / 2;
            positions.insert(node, (column, row));
        }

        positions
    }

    fn turn((column, row): (i32, i32), orientation: usize) -> (i32, i32) {
        match orientation {
            0 => (column, row),
            1 => (-row, column),
            2 => (-column, -row),
            3 => (row, -column),
            4 => (-column, row),
            5 => (row, column),
            6 => (column, -row),
            7 => (-row, -column),
            _ => unreachable!(),
        }
    }
}
