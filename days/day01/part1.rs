use std::collections::HashMap;
use std::time::Instant;
use utils::{Parse, report_time};

fn main() {
    let input = include_str!("input.txt");

    let timer = Instant::now();

    let solution = solve(input);

    report_time(timer);

    println!("{solution}");
}

fn solve(input: &str) -> i64 {
    let mut id_counts: HashMap<i64, i64> = HashMap::new();
    for id in input.lines().int_per_line() {
        id_counts
            .entry(id)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    let mut id_counts = id_counts
        .iter()
        .map(|(id, count)| (*id, *count))
        .collect::<Vec<(i64, i64)>>();
    id_counts.sort_unstable_by_key(|(_, count)| -count);
    id_counts.iter().take(3).map(|(id, _)| id).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solves_the_example() {
        let input = include_str!("test.txt");
        assert_eq!(solve(input), 186276);
    }
}
