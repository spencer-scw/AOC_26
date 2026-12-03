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

fn solve(input: &str) -> i64 {
    let (trees, trees_vec) = parse(input);
    let mut total_squares: i64 = 0;

    for &(x, y) in &trees {
        for &(corner_x, corner_y) in &trees_vec {
            let size_x = corner_x - x;
            let size_y = corner_y - y;
            if size_x == 0 && size_y == 0 || size_x < 1 || size_y < 0 {
                continue;
            }
            let points: [(i64, i64); 2] = [
                (x + size_x - size_y, y + size_x + size_y),
                (x - size_y, y + size_x),
            ];

            if trees.contains(&points[0]) && trees.contains(&points[1]) {
                total_squares += 1;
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
