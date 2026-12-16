use std::collections::HashSet;
use std::fmt::Display;

use crate::common::MrWolf;

pub struct Solver;

impl MrWolf for Solver {
    fn solve_part1(input: &str) -> impl Display {
        let trees = Self::parse_trees(input);
        let mut count = 0;
        for &(y1, x1) in &trees {
            for &(y2, x2) in &trees {
                let size = x2 - x1;
                if size > 0
                    && y2 - y1 == size
                    && trees.contains(&(y2, x1))
                    && trees.contains(&(y1, x2))
                {
                    count += 1;
                }
            }
        }
        count
    }

    fn solve_part2(input: &str) -> impl Display {
        let trees = Self::parse_trees(input);
        let mut count = 0;
        for &(y1, x1) in &trees {
            for &(y2, x2) in &trees {
                if (y1, x1) == (y2, x2) {
                    continue;
                }
                
                let (dy, dx) = (y2 - y1, x2 - x1);
                let (y3, x3) = (y2 + dx, x2 - dy);
                let (y4, x4) = (y1 + dx, x1 - dy);
                if trees.contains(&(y3, x3)) && trees.contains(&(y4, x4)) {
                    count += 1;
                }
            }
        }
        count / 4
    }
}

impl Solver {

    fn parse_trees(input: &str) -> HashSet<(i32, i32)> {
        let mut trees = HashSet::new();
        for (y, line) in input.lines().enumerate() {
            for (x, char) in line.chars().enumerate() {
                if char == '#' {
                    trees.insert((y as i32, x as i32));
                }
            }
        }

        trees
    }
}