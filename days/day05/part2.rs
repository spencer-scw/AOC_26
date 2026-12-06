mod shared;
use std::{collections::HashSet, time::Instant};
use utils::report_time;

use crate::shared::{buttons, press_button};

fn main() {
    let input = include_str!("input.txt");

    let timer = Instant::now();

    let solution = solve(input);

    report_time(timer);

    println!("{solution}");
}

fn solve(input: &str) -> i64 {
    let mut unique_results: HashSet<i64> = HashSet::from([0]);
    let mut previous_results_count = 99;
    while unique_results.len() != previous_results_count {
        previous_results_count = unique_results.len();
        let mut new_results = HashSet::<i64>::new();
        for &result in &unique_results {
            for button in buttons(input) {
                let result = press_button(button, result);
                if result.to_string().chars().count() <= 4 {
                    new_results.insert(result);
                }
            }
        }
        unique_results.extend(new_results);
    }

    unique_results.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solves_the_example() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(solve(input), 35332647);
    }
}
