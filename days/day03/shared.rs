use rustc_hash::FxHashSet;

type HashSetAndVec = (FxHashSet<(i64, i64)>, Vec<(i64, i64)>);

pub fn parse(input: &str) -> HashSetAndVec {
    // let mut trees: FxHashSet<(i64, i64)> = FxHashSet::default();
    let mut trees_vec: Vec<(i64, i64)> = Vec::new();
    for (y, line) in input.lines().enumerate() {
        for (x, plot) in line.chars().enumerate() {
            if plot == '#' {
                trees_vec.push((x as i64, y as i64));
            }
        }
    }
    let trees = trees_vec.iter().copied().collect();
    (trees, trees_vec)
}
