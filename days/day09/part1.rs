mod shared;
use std::time::Instant;
use utils::report_time;

use crate::shared::{parse, print_time};

fn main() {
    let input = include_str!("input.txt");

    let timer = Instant::now();

    let solution = solve(input);

    report_time(timer);

    println!("{solution}");
}

fn solve(input: &str) -> usize {
    let mut board = parse(input);

    board.deduce_traces(true, vec![]);

    println!("{board}");

    print_time(&board)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solves_the_example() {
        let input = include_str!("test.txt");
        assert_eq!(solve(input), 1853455);
    }
}
