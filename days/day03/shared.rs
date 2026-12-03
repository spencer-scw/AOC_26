use std::collections::HashSet;

pub fn parse(input: &str) -> HashSet<(i64, i64)> {
    let mut trees: HashSet<(i64, i64)> = HashSet::new();
    for (y, line) in input.lines().enumerate() {
        for (x, plot) in line.chars().enumerate() {
            if plot == '#' {
                trees.insert((x as i64, y as i64));
            }
        }
    }
    trees
}

pub fn forest_size(input: &str) -> (i64, i64) {
    let width = input.lines().next().unwrap().len();
    let height = input.lines().count();
    (width as i64, height as i64)
}
