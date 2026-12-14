use std::fmt::Display;

// "I solve problems." "Good, we got one." "So I heard."
pub trait MrWolf {
    fn solve_part1(input: &str) -> impl Display;
    fn solve_part2(input: &str) -> impl Display;
}
