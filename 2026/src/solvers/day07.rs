use std::collections::HashMap;
use std::fmt::Display;

use crate::common::MrWolf;

pub struct Solver;

type Instructions = HashMap<String, Instruction>;
type Point = (i32, i32);

impl MrWolf for Solver {
    fn solve_part1(input: &str) -> impl Display {
        let instructions = Self::parse(input);
        let (y, x) = Self::locate("SHOVEL", &instructions);
        format!("{y},{x}")
    }

    fn solve_part2(input: &str) -> impl Display {
        // there are multiple entries for the same location
        let instructions: Vec<(String, Instruction)> =
            input.lines().map(Self::parse_line).collect();
        let (y, x) = Self::solve_for("X", &instructions);
        format!("{y},{x}")
    }
}

impl Solver {
    fn parse(input: &str) -> Instructions {
        input.lines().map(Self::parse_line).collect()
    }

    fn parse_line(line: &str) -> (String, Instruction) {
        let (location, instruction) = line.split_once(" is ").unwrap();
        (location.to_string(), Instruction::parse(instruction))
    }

    fn locate(name: &str, instructions: &Instructions) -> Point {
        match &instructions[name] {
            Instruction::At(position) => *position,
            Instruction::From((offset_y, offset_x), location) => {
                let (y, x) = Self::locate(location, instructions);
                (y + offset_y, x + offset_x)
            }
            Instruction::Between(a, b) => {
                let (a_y, a_x) = Self::locate(a, instructions);
                let (b_y, b_x) = Self::locate(b, instructions);
                ((a_y + b_y) / 2, (a_x + b_x) / 2)
            }
        }
    }

    // solve as a system of equations
    fn solve_for(target: &str, instructions: &[(String, Instruction)]) -> Point {
        let mut columns: HashMap<&str, usize> = HashMap::new();
        for (name, instruction) in instructions {
            let mentioned = match instruction {
                Instruction::At(_) => vec![name.as_str()],
                Instruction::From(_, location) => vec![name.as_str(), location.as_str()],
                Instruction::Between(a, b) => vec![name.as_str(), a.as_str(), b.as_str()],
            };
            for name in mentioned {
                let next = columns.len();
                columns.entry(name).or_insert(next);
            }
        }

        let unknowns = columns.len();
        let mut matrix: Vec<Vec<f64>> = Vec::new();
        for (name, instruction) in instructions {
            let mut row = vec![0.0; unknowns + 2];
            match instruction {
                // name = (y, x)
                Instruction::At((y, x)) => {
                    row[columns[name.as_str()]] += 1.0;
                    row[unknowns] = *y as f64;
                    row[unknowns + 1] = *x as f64;
                }
                // name - location = (dy, dx)
                Instruction::From((dy, dx), location) => {
                    row[columns[name.as_str()]] += 1.0;
                    row[columns[location.as_str()]] -= 1.0;
                    row[unknowns] = *dy as f64;
                    row[unknowns + 1] = *dx as f64;
                }
                // 2 * name - a - b = 0
                Instruction::Between(a, b) => {
                    row[columns[name.as_str()]] += 2.0;
                    row[columns[a.as_str()]] -= 1.0;
                    row[columns[b.as_str()]] -= 1.0;
                }
            }
            matrix.push(row);
        }

        Self::solve_matrix(&mut matrix, unknowns);

        let column = columns[target];
        let row = matrix
            .iter()
            .find(|row| (row[column] - 1.0).abs() < 1e-9)
            .expect("target can't be worked out");
        let others = (0..unknowns)
            .filter(|&j| j != column && row[j].abs() > 1e-9)
            .count();
        assert_eq!(others, 0, "target depends on unknown names");
        (row[unknowns].round() as i32, row[unknowns + 1].round() as i32)
    }

    // ported the gaussian elimination logic from 2023 day 24
    fn solve_matrix(matrix: &mut [Vec<f64>], unknowns: usize) {
        let mut start = 0;
        for column in 0..unknowns {
            if start == matrix.len() {
                break;
            }
            if !Self::partial_pivot(matrix, start, column) {
                continue;
            }
            Self::eliminate(matrix, start, column);
            start += 1;
        }
    }

    fn partial_pivot(matrix: &mut [Vec<f64>], start: usize, column: usize) -> bool {
        let mut pivot_index = start;
        for i in start + 1..matrix.len() {
            if matrix[i][column].abs() > matrix[pivot_index][column].abs() {
                pivot_index = i;
            }
        }
        if matrix[pivot_index][column].abs() < 1e-9 {
            return false;
        }
        matrix.swap(pivot_index, start);
        true
    }

    fn eliminate(matrix: &mut [Vec<f64>], start: usize, column: usize) {
        let pivot = matrix[start][column];
        for value in matrix[start].iter_mut() {
            *value /= pivot;
        }

        let pivot_row = matrix[start].clone();
        for (i, row) in matrix.iter_mut().enumerate() {
            let factor = row[column];
            if i == start || factor == 0.0 {
                continue;
            }
            for (value, pivot_value) in row.iter_mut().zip(&pivot_row) {
                *value -= factor * pivot_value;
            }
        }
    }
}

enum Instruction {
    At(Point),
    From(Point, String),
    Between(String, String),
}

impl Instruction {
    fn parse(source: &str) -> Instruction {
        match source {
            _ if source.starts_with("at ") => Instruction::At(Self::parse_pair(&source[3..])),
            _ if source.starts_with("between ") => {
                let (a, b) = source[8..].split_once(" and ").unwrap();
                Instruction::Between(a.to_string(), b.to_string())
            }
            _ => {
                let (coord, location) = source.split_once(" from ").unwrap();
                Instruction::From(Self::parse_pair(coord), location.to_string())
            }
        }
    }

    fn parse_pair(text: &str) -> Point {
        let (first, second) = text.split_once(',').unwrap();
        (first.parse().unwrap(), second.parse().unwrap())
    }
}
