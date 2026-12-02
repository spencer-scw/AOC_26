mod shared;
use std::time::Instant;
use utils::report_time;

use crate::shared::{index_of_color, length_of_program};

fn main() {
    let input = include_str!("input.txt");

    let timer = Instant::now();

    let solution = solve(input);

    report_time(timer);

    println!("{solution}");
}

fn rearrange(program: &str) -> String {
    let mut program_colors: Vec<char> = program.trim().chars().collect();
    program_colors.sort_unstable_by_key(|&color| -index_of_color(color).unwrap());
    program_colors.iter().collect()
}

fn solve(input: &str) -> i64 {
    let optimal = rearrange(input);
    length_of_program(&optimal)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solves_example_0() {
        let input = "rybryb";
        assert_eq!(rearrange(input), "rrbbyy");
        assert_eq!(solve(input), 32);
    }
    #[test]
    fn solves_example_1() {
        let input = "vrvbvg";
        assert_eq!(rearrange(input), "rvvvbg");
        assert_eq!(solve(input), 33);
    }
    #[test]
    fn solves_example_2() {
        let input = "groovyyoyo";
        assert_eq!(solve(input), 55);
    }
    #[test]
    fn solves_example_3() {
        let input = "roygbvroygbvroygbv";
        assert_eq!(solve(input), 103);
    }
}
