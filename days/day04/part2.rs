mod shared;
use std::time::Instant;
use utils::report_time;

use crate::shared::find_optimal_instructions;

fn main() {
    let input = include_str!("input.txt");

    let timer = Instant::now();

    let solution = solve(input);

    report_time(timer);

    println!("{solution}");
}

fn solve(input: &str) -> i64 {
    let barcode = &input.replace("\n", "");
    find_optimal_instructions(barcode).chars().count() as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solves_example() {
        let input = include_str!("test.txt");
        assert_eq!(solve(input), 16);
    }
}
