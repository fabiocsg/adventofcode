use crate::common::MrWolf;
use std::fmt::Display;

pub struct Solver;

type Range = (i64, i64);

const SEED: i64 = 2026;
const TARGET: i64 = 2026;

impl MrWolf for Solver {
    fn solve_part1(input: &str) -> impl Display {
        input
            .lines()
            .map(|line| Self::parse_instruction(line))
            .fold(SEED, |acc, instruction| Self::apply(acc, instruction))
    }

    fn solve_part2(input: &str) -> impl Display {
        input
            .lines()
            .rev()
            .map(|line| Self::parse_instruction(line))
            .fold(vec![(TARGET, TARGET)], |ranges, instruction| {
                Self::find_seeds(ranges, instruction)
            })
            .iter()
            .map(|(from, to)| to - from + 1)
            .sum::<i64>()
    }
}

impl Solver {
    fn parse_instruction(source: &str) -> Instruction {
        let expression = &source[6..];
        let (op, cond) = expression
            .split_once(" if ")
            .unwrap_or((expression, ""));

        let operation = Self::parse_operation(op);
        let condition = Self::parse_condition(cond);

        Instruction {
            operation,
            condition,
        }
    }

    fn parse_operation(op: &str) -> Operation {
        let split = op.split(' ').collect::<Vec<_>>();
        match split[1] {
            "-" => Operation {
                value: split[0].parse().unwrap(),
                operand: Operand::Minus,
            },
            "+" => Operation {
                value: split[2].parse().unwrap(),
                operand: Operand::Plus,
            },
            _ => unreachable!(),
        }
    }

    fn parse_condition(op: &str) -> Option<Condition> {
        if op == "" {
            return None;
        }

        let split = op.split(' ').collect::<Vec<_>>();
        match split[1] {
            ">" => Some(Condition {
                value: split[2].parse().unwrap(),
                comparison: Comparison::Greater,
            }),
            "<" => Some(Condition {
                value: split[2].parse().unwrap(),
                comparison: Comparison::Less,
            }),
            _ => unreachable!(),
        }
    }

    fn apply(source: i64, instruction: Instruction) -> i64 {
        if instruction.condition.is_some() {
            let condition = instruction.condition.unwrap();
            let applies = match condition.comparison {
                Comparison::Greater => source > condition.value,
                Comparison::Less => source < condition.value,
            };
            if !applies {
                return source;
            }
        }

        match instruction.operation.operand {
            Operand::Minus => instruction.operation.value - source,
            Operand::Plus => source + instruction.operation.value,
        }
    }

    fn find_seeds(ranges: Vec<Range>, instruction: Instruction) -> Vec<Range> {
        let mut before = vec![];
        for range in ranges {
            let changed = Self::undo(range, &instruction.operation);
            if instruction.condition.is_none() {
                before.push(changed);
            } else {
                let condition = instruction.condition.as_ref().unwrap();
                before.push(Self::satisfies(changed, condition));
                before.push(Self::doesnt_satisfy(range, condition));
            }
        }
        before.retain(|(from, to)| from <= to);
        Self::join_neighbours(before)
    }

    fn undo((from, to): Range, operation: &Operation) -> Range {
        match operation.operand {
            Operand::Minus => (operation.value - to, operation.value - from),
            Operand::Plus => (from - operation.value, to - operation.value),
        }
    }

    fn satisfies((from, to): Range, condition: &Condition) -> Range {
        match condition.comparison {
            Comparison::Greater => (from.max(condition.value + 1), to),
            Comparison::Less => (from, to.min(condition.value - 1)),
        }
    }

    fn doesnt_satisfy((from, to): Range, condition: &Condition) -> Range {
        match condition.comparison {
            Comparison::Greater => (from, to.min(condition.value)),
            Comparison::Less => (from.max(condition.value), to),
        }
    }

    fn join_neighbours(mut ranges: Vec<Range>) -> Vec<Range> {
        ranges.sort();
        let mut joined: Vec<Range> = vec![];
        for (from, to) in ranges {
            if !joined.is_empty() && joined.last().unwrap().1 + 1 == from {
                joined.last_mut().unwrap().1 = to;
            } else {
                joined.push((from, to));
            }
        }
        joined
    }
}

struct Instruction {
    operation: Operation,
    condition: Option<Condition>,
}

struct Operation {
    value: i64,
    operand: Operand,
}

enum Operand {
    Plus,
    Minus,
}

struct Condition {
    comparison: Comparison,
    value: i64,
}

enum Comparison {
    Greater,
    Less,
}
