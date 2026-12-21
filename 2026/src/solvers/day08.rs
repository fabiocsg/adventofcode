use std::fmt::Display;
use crate::common::MrWolf;

pub struct Solver;

const ADD: usize = 100_000_000_000_000;

impl MrWolf for Solver {
    fn solve_part1(input: &str) -> impl Display {
        let (seed, start, length) = Self::parse(input);
        Self::password(seed, start, length)
    }

    fn solve_part2(input: &str) -> impl Display {
        let (seed, start, length) = Self::parse(input);
        Self::password(seed, start + ADD, length)
    }
}

impl Solver {
    fn parse(input: &str) -> (&str, usize, usize) {
        let values: Vec<&str> = input
            .lines()
            .map(|line| line.split_once(": ").unwrap().1)
            .collect();

        let seed = values[0];
        let start = values[1].parse().unwrap();
        let length = values[2].parse().unwrap();

        (seed, start, length)
    }

    fn password(seed: &str, start: usize, length: usize) -> String {
        let from = start - 1;
        let to = from + length;
        (from..to)
            .map(|position| Self::letter_at(seed, position))
            .collect()
    }

    fn letter_at(seed: &str, position: usize) -> char {
        let mut i = position;

        while i >= seed.len() {
            let mut step = 1;
            let mut from = seed.len();
            while from + step <= i {
                from += step;
                step += 1;
            }

            let offset = i - from;
            i = 2 * step - 2 - offset;
        }

        seed.chars().nth(i).unwrap()
    }
}
