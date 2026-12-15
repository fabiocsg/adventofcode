use std::cmp::Reverse;
use std::collections::HashMap;
use std::fmt::Display;

use crate::common::MrWolf;

pub struct Solver;

const LAP: i32 = 6;
const START: i32 = 0;

impl MrWolf for Solver {
    fn solve_part1(input: &str) -> impl Display {
        let (distance, _) = Self::parse(input)
            .into_iter()
            .fold((0, START), |(distance, prev), value| {
                (distance + Self::step(prev, value), value)
            });

        distance
    }

    fn solve_part2(input: &str) -> impl Display {
        let sequence = Self::parse(input);
        let mut counts = Self::count(&sequence);
        counts.sort_unstable_by_key(|&(value, _)| Reverse(Self::step(START, value)));

        let mut distance = 0;
        let mut prev = START;
        for (value, times) in counts {
            distance += LAP * (times - 1) + Self::step(prev, value);
            prev = value;
        }

        distance
    }
}

impl Solver {
    fn parse(input: &str) -> Vec<i32> {
        input.trim().chars().map(Self::map_color_value).collect()
    }

    fn map_color_value(c: char) -> i32 {
        match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!(),
        }
    }

    fn step(from: i32, to: i32) -> i32 {
        match (to - from).rem_euclid(LAP) {
            0 => LAP,
            s => s,
        }
    }

    fn count(values: &[i32]) -> Vec<(i32, i32)> {
        let mut counter = HashMap::new();
        for &value in values {
            *counter.entry(value).or_insert(0) += 1;
        }
        counter.into_iter().collect()
    }
}