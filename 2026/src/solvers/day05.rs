use std::collections::{HashSet, VecDeque};
use std::fmt::Display;

use crate::common::MrWolf;

pub struct Solver;

impl MrWolf for Solver {
    fn solve_part1(input: &str) -> impl Display {
        let buttons: Vec<Button> = input.split_whitespace().map(Button::parse).collect();

        let mut sequences: Vec<Vec<&Button>> = Vec::new();
        sequences.push(vec![]);
        for a in &buttons {
            sequences.push(vec![a]);
            for b in &buttons {
                sequences.push(vec![a, b]);
                for c in &buttons {
                    sequences.push(vec![a, b, c]);
                }
            }
        }

        sequences
            .iter()
            .map(|sequence| Self::solve_sequence(sequence))
            .collect::<HashSet<i32>>()
            .iter()
            .sum::<i32>()
    }

    fn solve_part2(input: &str) -> impl Display {
        let buttons: Vec<Button> = input.split_whitespace().map(Button::parse).collect();

        let mut seen = HashSet::from([0]);
        let mut queue = VecDeque::from([0]);

        while !queue.is_empty() {
            let item = queue.pop_front().unwrap();
            buttons.iter().for_each(|button| {
                let next = button.press(item);
                if !seen.contains(&next) && next <= 9999 {
                    seen.insert(next);
                    queue.push_back(next);
                }
            })
        }
        seen.iter().sum::<i32>()
    }
}

impl Solver {
    fn solve_sequence(sequence: &[&Button]) -> i32 {
        let mut value = 0;
        for button in sequence {
            value = button.press(value);
        }
        value
    }
}

enum Button {
    Octal,
    Backspace,
    Multiply(i32),
    Divide(i32),
    Replace(String, String),
    Append(String),
}

impl Button {
    fn parse(token: &str) -> Button {
        let instruction = token.trim_matches(|c| c == '[' || c == ']');

        match instruction {
            "oct" => Button::Octal,
            "bksp" => Button::Backspace,
            _ if instruction.starts_with('*') => {
                Button::Multiply(instruction[1..].parse().unwrap())
            }
            _ if instruction.starts_with('/') => Button::Divide(instruction[1..].parse().unwrap()),
            _ if instruction.contains("->") => {
                let (from, to) = instruction.split_once("->").unwrap();
                Button::Replace(from.to_string(), to.to_string())
            }
            _ => Button::Append(instruction.to_string()),
        }
    }

    fn press(&self, value: i32) -> i32 {
        match self {
            Button::Octal => format!("{value:o}").parse().unwrap(),
            Button::Backspace => value / 10,
            Button::Multiply(n) => value * n,
            Button::Divide(n) => if value == 0 { 0 } else {value / n},
            Button::Replace(from, to) => value.to_string().replace(from, to).parse().unwrap(),
            Button::Append(digit) => format!("{value}{digit}").parse().unwrap(),
        }
    }
}
