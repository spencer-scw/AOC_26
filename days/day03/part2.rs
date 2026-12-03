mod shared;
use std::collections::HashSet;
use std::time::Instant;
use utils::report_time;

use crate::shared::{forest_size, parse};

fn main() {
    let input = include_str!("input.txt");

    let timer = Instant::now();

    let solution = solve(input);

    report_time(timer);

    println!("{solution}");
}

fn solve(input: &str) -> i64 {
    let trees = parse(input);
    let (forest_width, forest_height) = forest_size(input);
    let mut squares: HashSet<[(i64, i64); 4]> = HashSet::new();

    for &(x, y) in &trees {
        let max_x = forest_width - x;
        let max_y = forest_height - y;
        for size_x in 0..max_x {
            for size_y in 0..max_y {
                if size_x == 0 && size_y == 0 {
                    continue;
                }
                let mut points = [
                    (x, y),
                    (x + size_x, y + size_y),
                    (x + size_x - size_y, y + size_x + size_y),
                    (x - size_y, y + size_x),
                ];

                if trees.contains(&points[1])
                    && trees.contains(&points[2])
                    && trees.contains(&points[3])
                {
                    points.sort_unstable();
                    squares.insert(points);
                }
            }
        }
    }
    squares.len() as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solves_1a() {
        let input = include_str!("inputs/part2/1/a.txt");
        assert_eq!(solve(input), 1);
    }
    #[test]
    fn solves_1b() {
        let input = include_str!("inputs/part2/1/b.txt");
        assert_eq!(solve(input), 1);
    }
    #[test]
    fn solves_1c() {
        let input = include_str!("inputs/part2/1/c.txt");
        assert_eq!(solve(input), 1);
    }
    #[test]
    fn solves_1d() {
        let input = include_str!("inputs/part2/1/d.txt");
        assert_eq!(solve(input), 1);
    }

    #[test]
    fn solves_6a() {
        let input = include_str!("inputs/part2/6/a.txt");
        assert_eq!(solve(input), 6);
    }
    #[test]
    fn solves_6b() {
        let input = include_str!("inputs/part2/6/b.txt");
        assert_eq!(solve(input), 6);
    }

    #[test]
    fn solves_5() {
        let input = include_str!("inputs/part2/5.txt");
        assert_eq!(solve(input), 5);
    }
    #[test]
    fn solves_196() {
        let input = include_str!("inputs/part2/196.txt");
        assert_eq!(solve(input), 196);
    }
}
