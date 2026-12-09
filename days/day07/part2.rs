mod shared;
use itertools::Itertools;
use nalgebra::{DMatrix, DVector};
use std::{collections::HashMap, time::Instant};
use utils::report_time;

use crate::shared::{Location, parse_locations};

fn main() {
    let input = include_str!("input.txt");

    let timer = Instant::now();

    let solution = solve(input);

    report_time(timer);

    println!("{solution:?}");
}

fn solve(input: &str) -> (i64, i64) {
    let locations: HashMap<String, Location> = parse_locations(input);

    let location_indices: HashMap<String, usize> = locations
        .keys()
        .cloned()
        .unique()
        .enumerate()
        .map(|(i, loc)| (loc, i))
        .collect();

    let nrows = input.lines().count();
    let mut a: DMatrix<f64> = DMatrix::zeros(nrows, location_indices.len());
    let mut b: DMatrix<f64> = DMatrix::zeros(nrows, 2);

    let mut row_index = 0;
    for (id, location) in &locations {
        let loc_id = location_indices[id];
        if let Some((x, y)) = &location.coordinates {
            b[(row_index, 0)] = *x as f64;
            b[(row_index, 1)] = *y as f64;
            a[(row_index, loc_id)] = 1.0;
            row_index += 1;
        }
        for offset in &location.offsets {
            b[(row_index, 0)] = offset.amount.0 as f64;
            b[(row_index, 1)] = offset.amount.1 as f64;
            a[(row_index, loc_id)] = 1.0;
            a[(row_index, location_indices[&offset.from])] = -1.0;
            row_index += 1;
        }
        for between in &location.betweens {
            a[(row_index, loc_id)] = -1.0;
            a[(row_index, location_indices[&between.left])] = 0.5;
            a[(row_index, location_indices[&between.right])] = 0.5;
            row_index += 1;
        }
    }

    let x_solved = a.svd(true, true).solve(&b, 0.001).unwrap();
    (
        x_solved[(location_indices["X"], 0)].round() as i64,
        x_solved[(location_indices["X"], 1)].round() as i64,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solves_the_example() {
        let input = include_str!("tiny.txt");
        assert_eq!(solve(input), (12, 12));
    }
}
