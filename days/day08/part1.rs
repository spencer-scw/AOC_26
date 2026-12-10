mod shared;
use std::time::Instant;
use utils::report_time;

use crate::shared::{get_password, parse};

fn main() {
    let input = include_str!("input.txt");

    let timer = Instant::now();

    let solution = solve(input);

    report_time(timer);

    println!("{solution}");
}

fn solve(input: &str) -> String {
    let (seed, start_index, length) = parse(input);
    get_password(seed, start_index, length)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solves_the_example() {
        assert_eq!(get_password("abcde", 60, 8), "dceacbed");
    }
}
