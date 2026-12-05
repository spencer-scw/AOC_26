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
    let mut total = 0;
    for damaged_barcode in input.lines() {
        total += find_optimal_instructions(damaged_barcode).chars().count();
    }
    total as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        let input = "rgbrgbrgbr";
        assert_eq!(find_optimal_instructions(input).chars().count(), 3);
    }
    #[test]
    fn example_2() {
        let input = "?rv";
        assert_eq!(find_optimal_instructions(input).chars().count(), 2);
    }
    #[test]
    fn example_3() {
        let input = "o??v???y";
        assert_eq!(find_optimal_instructions(input).chars().count(), 5);
    }
    #[test]
    fn example_4() {
        let input = "??bg?v??";
        assert_eq!(find_optimal_instructions(input).chars().count(), 4);
    }
    #[test]
    fn example_5() {
        let input = "??b?????";
        assert_eq!(find_optimal_instructions(input).chars().count(), 1);
    }
    #[test]
    fn example_6() {
        let input = "???";
        assert_eq!(find_optimal_instructions(input).chars().count(), 1);
    }
}
