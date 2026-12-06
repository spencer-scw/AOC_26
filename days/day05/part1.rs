mod shared;
use itertools::{Itertools, repeat_n};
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

fn press_buttons(button_combo: Vec<String>) -> i64 {
    let mut screen: i64 = 0;
    for button in button_combo {
        screen = press_button(button, screen)
    }
    screen
}

fn solve(input: &str) -> i64 {
    let mut unique_results = HashSet::<i64>::new();
    let three_button_combos = repeat_n(buttons(input).into_iter(), 3).multi_cartesian_product();
    let two_button_combos = repeat_n(buttons(input).into_iter(), 2).multi_cartesian_product();
    let one_button_combos = repeat_n(buttons(input).into_iter(), 1).multi_cartesian_product();

    let button_combos = three_button_combos
        .chain(two_button_combos)
        .chain(one_button_combos);

    for button_combo in button_combos {
        unique_results.insert(press_buttons(button_combo));
    }

    unique_results.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solves_the_example() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(solve(input), 4268);
    }
}
