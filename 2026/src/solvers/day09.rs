use crate::common::MrWolf;
use std::collections::{HashMap, VecDeque};
use std::fmt::Display;

pub struct Solver;

type Point = (i32, i32);
type Board = HashMap<Point, Tile>;
type Buckets = HashMap<Point, i32>;

impl MrWolf for Solver {
    fn solve_part1(input: &str) -> impl Display {
        let mut board = Self::parse_board(input);
        Self::fill_forced_tiles(&mut board);
        Self::total_cost(&board)
    }

    fn solve_part2(input: &str) -> impl Display {
        let mut board = Self::parse_board(input);
        Self::fill_forced_tiles(&mut board);
        Self::fill_single_loop(&mut board);
        Self::total_cost(&board)
    }
}

impl Solver {
    fn parse_board(source: &str) -> Board {
        let mut board = HashMap::new();
        for (y, line) in source.lines().enumerate() {
            for (x, char) in line.chars().enumerate() {
                board.insert((y as i32, x as i32), Tile::from(char));
            }
        }
        board
    }

    fn fill_forced_tiles(board: &mut Board) {
        let mut queue: VecDeque<Point> = board.keys().copied().collect();

        while !queue.is_empty() {
            let (y, x) = queue.pop_front().unwrap();
            if board.get(&(y, x)) != Some(&Tile::Unknown) {
                continue;
            }

            let up = *board.get(&(y - 1, x)).unwrap_or(&Tile::Obstruction);
            let down = *board.get(&(y + 1, x)).unwrap_or(&Tile::Obstruction);
            let left = *board.get(&(y, x - 1)).unwrap_or(&Tile::Obstruction);
            let right = *board.get(&(y, x + 1)).unwrap_or(&Tile::Obstruction);
            let result = Self::deduce_tile(&up, &down, &left, &right);
            if result != Tile::Unknown {
                board.insert((y, x), result);
                queue.extend([(y - 1, x), (y + 1, x), (y, x - 1), (y, x + 1)]);
            }
        }
    }

    fn fill_single_loop(board: &mut Board) {
        let mut buckets = Self::create_buckets(board);
        let mut unknown_points: Vec<Point> = board
            .keys()
            .copied()
            .filter(|point| board[point] == Tile::Unknown)
            .collect();

        while unknown_points.len() > 2 {
            for &(y, x) in &unknown_points {
                let up = Self::tile_if_connectable(board, &buckets, (y, x), (y - 1, x));
                let down = Self::tile_if_connectable(board, &buckets, (y, x), (y + 1, x));
                let left = Self::tile_if_connectable(board, &buckets, (y, x), (y, x - 1));
                let right = Self::tile_if_connectable(board, &buckets, (y, x), (y, x + 1));
                let result = Self::deduce_tile(&up, &down, &left, &right);
                if result != Tile::Unknown {
                    board.insert((y, x), result);
                    Self::merge_with_connected_points(&mut buckets, (y, x), result);
                }
            }
            unknown_points.retain(|point| board[point] == Tile::Unknown);
        }

        Self::fill_forced_tiles(board);
    }

    fn tile_if_connectable(board: &Board, buckets: &Buckets, from: Point, to: Point) -> Tile {
        let tile = *board.get(&to).unwrap_or(&Tile::Obstruction);
        let is_short_circuit = tile == Tile::Unknown && buckets[&from] == buckets[&to];
        if is_short_circuit {
            Tile::Obstruction
        } else {
            tile
        }
    }

    fn create_buckets(board: &Board) -> Buckets {
        let mut buckets: Buckets = board.keys().copied().zip(0..).collect();
        for (&point, &tile) in board {
            Self::merge_with_connected_points(&mut buckets, point, tile);
        }
        buckets
    }

    fn merge_with_connected_points(buckets: &mut Buckets, (y, x): Point, tile: Tile) {
        for (dy, dx) in tile.connections() {
            let bucket = buckets[&(y, x)];
            let connected_bucket = buckets[&(y + dy, x + dx)];
            if bucket == connected_bucket {
                continue;
            }
            for id in buckets.values_mut() {
                if *id == connected_bucket {
                    *id = bucket;
                }
            }
        }
    }

    fn deduce_tile(up: &Tile, down: &Tile, left: &Tile, right: &Tile) -> Tile {
        let connects_up = up.connects_to(DOWN);
        let connects_down = down.connects_to(UP);
        let connects_left = left.connects_to(RIGHT);
        let connects_right = right.connects_to(LEFT);

        let shape =
            Self::tile_connecting(connects_up, connects_down, connects_left, connects_right);
        if shape != Tile::Unknown {
            return shape;
        }

        let could_up = connects_up || *up == Tile::Unknown;
        let could_down = connects_down || *down == Tile::Unknown;
        let could_left = connects_left || *left == Tile::Unknown;
        let could_right = connects_right || *right == Tile::Unknown;
        Self::tile_connecting(could_up, could_down, could_left, could_right)
    }

    fn tile_connecting(up: bool, down: bool, left: bool, right: bool) -> Tile {
        match (up, down, left, right) {
            (true, true, false, false) => Tile::Vertical,
            (false, false, true, true) => Tile::Horizontal,
            (true, false, true, false) => Tile::CornerJ,
            (true, false, false, true) => Tile::CornerL,
            (false, true, true, false) => Tile::Corner7,
            (false, true, false, true) => Tile::CornerF,
            _ => Tile::Unknown,
        }
    }

    fn total_cost(board: &Board) -> i64 {
        board
            .iter()
            .map(|((y, x), tile)| Self::tile_cost(*y, *x, *tile))
            .sum()
    }

    fn tile_cost(y: i32, x: i32, tile: Tile) -> i64 {
        tile.cost() * (1 + y + x * 1000) as i64
    }
}

const UP: Point = (-1, 0);
const DOWN: Point = (1, 0);
const LEFT: Point = (0, -1);
const RIGHT: Point = (0, 1);

#[derive(Clone, Copy, PartialEq)]
enum Tile {
    Unknown,
    Obstruction,
    Vertical,
    Horizontal,
    CornerF,
    Corner7,
    CornerJ,
    CornerL,
}

impl Tile {
    fn from(char: char) -> Tile {
        match char {
            '.' => Tile::Unknown,
            '#' => Tile::Obstruction,
            '|' => Tile::Vertical,
            '-' => Tile::Horizontal,
            'F' => Tile::CornerF,
            '7' => Tile::Corner7,
            'J' => Tile::CornerJ,
            'L' => Tile::CornerL,
            _ => panic!(),
        }
    }

    fn connections(self) -> &'static [Point] {
        match self {
            Tile::Unknown | Tile::Obstruction => &[],
            Tile::Vertical => &[UP, DOWN],
            Tile::Horizontal => &[LEFT, RIGHT],
            Tile::CornerF => &[DOWN, RIGHT],
            Tile::Corner7 => &[DOWN, LEFT],
            Tile::CornerL => &[UP, RIGHT],
            Tile::CornerJ => &[UP, LEFT],
        }
    }

    fn cost(self) -> i64 {
        match self {
            Tile::Unknown | Tile::Obstruction => 0,
            Tile::Vertical => 2,
            Tile::Horizontal => 3,
            Tile::CornerF => 5,
            Tile::Corner7 => 7,
            Tile::CornerL => 11,
            Tile::CornerJ => 13,
        }
    }

    fn connects_to(self, side: Point) -> bool {
        self.connections().contains(&side)
    }
}
