mod common;
mod solvers;

use std::{env, fmt::Display, fs, process, time::Instant};

use common::MrWolf;
use solvers::*;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    let (day, input_path) = match args.as_slice() {
        [day, path] => match day.parse::<u32>() {
            Ok(day) => (day, path),
            Err(_) => usage(),
        },
        _ => usage(),
    };

    let input = match fs::read_to_string(input_path) {
        Ok(text) => text,
        Err(err) => {
            eprintln!("Cannot read {input_path}: {err}");
            usage();
        }
    };

    let solver: fn(&str) = match day {
        1 => solve::<day01::Solver>,
        2 => solve::<day02::Solver>,
        3 => solve::<day03::Solver>,
        4 => solve::<day04::Solver>,
        5 => solve::<day05::Solver>,
        6 => solve::<day06::Solver>,
        7 => solve::<day07::Solver>,
        8 => solve::<day08::Solver>,
        9 => solve::<day09::Solver>,
        10 => solve::<day10::Solver>,
        11 => solve::<day11::Solver>,
        _ => {
            println!("Not there yet ;)");
            return;
        }
    };

    solver(&input);
}

fn usage() -> ! {
    eprintln!("Usage: cargo run --release -- <day:int> <inputFilePath:string>");
    process::exit(1);
}

fn solve<TSolver: MrWolf>(input: &str) {
    solve_with_execution_time("Part 1", || TSolver::solve_part1(input));
    solve_with_execution_time("Part 2", || TSolver::solve_part2(input));
}

fn solve_with_execution_time<TResult: Display>(name: &str, solver: impl FnOnce() -> TResult) {
    let start = Instant::now();
    let result = solver();
    let seconds = start.elapsed().as_secs_f64();

    println!("{name}: {result}");
    println!("Solved in {seconds:.3}s.");
    println!();
}
