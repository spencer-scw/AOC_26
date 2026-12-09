mod shared;
use std::{collections::HashSet, time::Instant};
use utils::report_time;

use crate::shared::{parse_locations, recursive_find_location};

fn main() {
    let input = include_str!("input.txt");

    let timer = Instant::now();

    let solution = solve(input);

    report_time(timer);

    println!("{solution:?}");
}

fn solve(input: &str) -> (i64, i64) {
    let locations = parse_locations(input);
    let mut visited = HashSet::new();

    // println!("{locations:#?}");
    recursive_find_location("SHOVEL", &locations, &mut visited, 0).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solves_the_example() {
        let input = include_str!("test.txt");
        assert_eq!(solve(input), (10185, 13797));
    }
}
