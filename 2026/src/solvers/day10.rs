use crate::common::MrWolf;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use std::fmt::Display;

pub struct Solver;

type Point = (i32, i32);
type Region = HashMap<Point, Tile>;

impl MrWolf for Solver {
    fn solve_part1(input: &str) -> impl Display {
        input
            .split("\n\n")
            .map(Self::parse_region)
            .map(|region| Self::solve_region(&region))
            .product::<i64>()
    }

    fn solve_part2(input: &str) -> impl Display {
        input
            .split("\n\n")
            .map(Self::parse_region)
            .map(|region| Self::shared_moves_to_shelters(&region))
            .product::<i64>()
    }
}

impl Solver {
    fn parse_region(source: &str) -> Region {
        let mut region = HashMap::new();
        for (y, line) in source.lines().enumerate() {
            for (x, char) in line.chars().enumerate() {
                region.insert((y as i32, x as i32), Tile::from(char));
            }
        }
        region
    }

    fn solve_region(region: &Region) -> i64 {
        Self::find_robots(region)
            .into_iter()
            .map(|robot| Self::moves_to_shelter(robot, region))
            .sum()
    }

    fn find_robots(region: &Region) -> Vec<Point> {
        region
            .keys()
            .copied()
            .filter(|point| region[point] == Tile::Robot)
            .collect()
    }

    fn moves_to_shelter(robot: Point, region: &Region) -> i64 {
        let mut visited = HashSet::from([robot]);
        let mut queue = VecDeque::from([(robot, 0)]);

        while !queue.is_empty() {
            let (from, steps) = queue.pop_front().unwrap();
            if region[&from] == Tile::Shelter {
                return steps;
            }
            for point in Self::possible_moves(from, region) {
                if visited.insert(point) {
                    queue.push_back((point, steps + 1));
                }
            }
        }

        panic!()
    }

    fn possible_moves((y, x): Point, region: &Region) -> Vec<Point> {
        [(y - 1, x), (y + 1, x), (y, x - 1), (y, x + 1)]
            .into_iter()
            .filter(|point| region.contains_key(point) && region[point] != Tile::Crystal)
            .collect()
    }

    fn shared_moves_to_shelters(region: &Region) -> i64 {
        let distances = Self::distances_to_shelter(region);
        let mut visited = HashSet::new();
        let mut queue = BinaryHeap::from([(Reverse(0), 0, Self::find_robots(region))]);

        while !queue.is_empty() {
            let (_, moves, robots) = queue.pop().unwrap();
            if robots.iter().all(|robot| region[robot] == Tile::Shelter) {
                return moves;
            }
            if !visited.insert(robots.clone()) {
                continue;
            }
            for direction in DIRECTIONS {
                let moved_robots: Vec<Point> = robots
                    .iter()
                    .map(|robot| Self::apply_move(*robot, direction, region))
                    .collect();
                let farthest = moved_robots
                    .iter()
                    .map(|robot| distances[robot])
                    .max()
                    .unwrap();
                let fewest_total_moves = moves + 1 + farthest;
                queue.push((Reverse(fewest_total_moves), moves + 1, moved_robots));
            }
        }

        panic!()
    }

    fn distances_to_shelter(region: &Region) -> HashMap<Point, i64> {
        region
            .keys()
            .filter(|point| region[point] != Tile::Crystal)
            .map(|point| (*point, Self::moves_to_shelter(*point, region)))
            .collect()
    }

    fn apply_move(from: Point, (dy, dx): Point, region: &Region) -> Point {
        let target = (from.0 + dy, from.1 + dx);
        if Self::possible_moves(from, region).contains(&target) {
            target
        } else {
            from
        }
    }
}

const DIRECTIONS: [Point; 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

#[derive(PartialEq)]
enum Tile {
    Path,
    Crystal,
    Shelter,
    Robot,
}

impl Tile {
    fn from(char: char) -> Tile {
        match char {
            '.' => Tile::Path,
            '#' => Tile::Crystal,
            'S' => Tile::Shelter,
            '@' => Tile::Robot,
            _ => panic!(),
        }
    }
}
