mod shared;
use std::time::Instant;
use utils::report_time;

use crate::shared::length_of_program;

fn main() {
    let input = include_str!("input.txt");

    let timer = Instant::now();

    let solution = solve(input);

    report_time(timer);

    println!("{solution}");
}

fn solve(input: &str) -> i64 {
    length_of_program(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solves_example_0() {
        let input = "obbvb";
        assert_eq!(solve(input), 16);
    }
    #[test]
    fn solves_example_1() {
        let input = "roygbv";
        assert_eq!(solve(input), 11);
    }
    #[test]
    fn solves_example_2() {
        let input = "vbgyor";
        assert_eq!(solve(input), 30);
    }
    #[test]
    fn solves_example_3() {
        let input = "vvvvvv";
        assert_eq!(solve(input), 35);
    }
}
