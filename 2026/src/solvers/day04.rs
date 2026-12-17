use std::fmt::Display;

use crate::common::MrWolf;

pub struct Solver;

impl MrWolf for Solver {
    fn solve_part1(input: &str) -> impl Display {
        input.lines().map(Self::find_code_len).sum::<i32>()
    }

    fn solve_part2(input: &str) -> impl Display {
        Self::find_code_len(&input.lines().collect::<String>())
    }
}

impl Solver {
    fn find_code_len(line: &str) -> i32 {
        for len in 1..=line.len() {
            if Self::repeats_at_interval(&line, len) {
                return len as i32;
            }
        }

        panic!("no code found: {line}");
    }

    fn repeats_at_interval(line: &str, len: usize) -> bool {
        let chars: Vec<char> = line.chars().collect();
        let mut pattern: Vec<char> = chars[..len].to_vec();

        for chunk in chars.chunks(len) {
            for (i, &c) in chunk.iter().enumerate() {
                if c == '?' {
                    continue;
                }
                if pattern[i] == '?' {
                    pattern[i] = c;
                } else if pattern[i] != c {
                    return false;
                }
            }
        }

        true
    }
}
