use std::collections::HashMap;
use std::fmt::Display;

use crate::common::MrWolf;

pub struct Solver;

impl MrWolf for Solver {
    fn solve_part1(input: &str) -> impl Display {
        Self::solve(input, false)
    }

    fn solve_part2(input: &str) -> impl Display {
        Self::solve(input, true)
    }
}

impl Solver {
    fn solve(input: &str, sort_ascending: bool) -> i64 {
        let values = Self::parse(input);
        let mut counts = Self::count(&values);
        Self::sort(&mut counts, sort_ascending);
        counts.iter().take(3).map(|&(v, _)| v).product::<i64>()
    }

    fn parse(input: &str) -> Vec<i64> {
        input
            .lines()
            .map(|l| l.parse::<i64>().unwrap())
            .collect::<Vec<_>>()
    }

    fn count(values: &[i64]) -> Vec<(i64, i32)> {
        let mut counter = HashMap::new();
        values
            .iter()
            .for_each(|&v| *counter.entry(v).or_insert(0) += 1);

        counter.into_iter().collect::<Vec<_>>()
    }

    fn sort(counts: &mut [(i64, i32)], ascending: bool) {
        counts.sort_unstable_by(|a, b| {
            if ascending {
                a.1.cmp(&b.1)
            } else {
                b.1.cmp(&a.1)
            }
        });
    }
}
