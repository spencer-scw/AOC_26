mod shared;
use std::time::Instant;
use utils::report_time;

use crate::shared::parse;

fn main() {
    let input = include_str!("input.txt");

    let timer = Instant::now();

    let solution = solve(input);

    report_time(timer);

    println!("{solution}");
}

fn forest_size(input: &str) -> (i64, i64) {
    let width = input.lines().next().unwrap().len();
    let height = input.lines().count();
    (width as i64, height as i64)
}

fn solve(input: &str) -> i64 {
    let (trees, _) = parse(input);
    let (forest_width, forest_height) = forest_size(input);
    let mut total_squares: i64 = 0;

    for x in 0..forest_width {
        for y in 0..forest_height {
            if trees.contains(&(x, y)) {
                let max_size = (forest_width - x).min(forest_height - y);
                for size in 1..max_size {
                    if trees.contains(&(x + size, y))
                        && trees.contains(&(x, y + size))
                        && trees.contains(&(x + size, y + size))
                    {
                        total_squares += 1;
                    }
                }
            }
        }
    }
    total_squares
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solves_1a() {
        let input = include_str!("inputs/part1/1/a.txt");
        assert_eq!(solve(input), 1);
    }
    #[test]
    fn solves_1b() {
        let input = include_str!("inputs/part1/1/b.txt");
        assert_eq!(solve(input), 1);
    }
    #[test]
    fn solves_1c() {
        let input = include_str!("inputs/part1/1/c.txt");
        assert_eq!(solve(input), 1);
    }
    #[test]
    fn solves_1d() {
        let input = include_str!("inputs/part1/1/d.txt");
        assert_eq!(solve(input), 1);
    }

    #[test]
    fn solves_2a() {
        let input = include_str!("inputs/part1/2/a.txt");
        assert_eq!(solve(input), 2);
    }
    #[test]
    fn solves_2b() {
        let input = include_str!("inputs/part1/2/b.txt");
        assert_eq!(solve(input), 2);
    }
    #[test]
    fn solves_2c() {
        let input = include_str!("inputs/part1/2/c.txt");
        assert_eq!(solve(input), 2);
    }
    #[test]
    fn solves_2d() {
        let input = include_str!("inputs/part1/2/d.txt");
        assert_eq!(solve(input), 2);
    }

    #[test]
    fn solves_5() {
        let input = include_str!("inputs/part1/5.txt");
        assert_eq!(solve(input), 5);
    }
    #[test]
    fn solves_30() {
        let input = include_str!("inputs/part1/30.txt");
        assert_eq!(solve(input), 30);
    }
}
