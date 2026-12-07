mod shared;
use std::{collections::HashSet, time::Instant};
use utils::report_time;

use crate::shared::parse_connections;

fn main() {
    let input = include_str!("input.txt");

    let timer = Instant::now();

    let solution = solve(input);

    report_time(timer);

    println!("{solution}");
}

fn solve(input: &str) -> usize {
    let mut connections = parse_connections(input);

    let mut edges: HashSet<usize> = HashSet::new();
    while connections.len() > 1 {
        let mut new_edges: HashSet<usize> = HashSet::new();
        for (left, right) in connections.iter_mut() {
            right.retain(|c| !edges.contains(c));
            if right.len() < 4 {
                new_edges.insert(*left);
            }
        }
        edges.extend(new_edges);
        connections.retain(|left, _| !edges.contains(left));
    }
    *connections.keys().next().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solves_the_example() {
        let input = include_str!("test.txt");
        assert_eq!(solve(input), 6);
    }
}
