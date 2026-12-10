pub fn parse(input: &str) -> (&str, usize, usize) {
    let mut input_lines = input.lines().map(|line| line.rsplit_once(' ').unwrap().1);
    let seed = input_lines.next().unwrap();
    let start_index = input_lines.next().unwrap().parse().unwrap();
    let length = input_lines.next().unwrap().parse().unwrap();
    (seed, start_index, length)
}

// gets the smallest n number of iterations that generates the given index
fn get_n_for_index(seed_len: usize, index: usize) -> usize {
    let extra_needed = index - seed_len;
    ((((8 * extra_needed + 1) as f64).sqrt() - 1.0) / 2.0).ceil() as usize
}

fn triangular(n: usize) -> usize {
    ((n * n) + n) / 2
}

fn get_source_index(seed_len: usize, index: usize) -> usize {
    let mut i = index;
    // println!();
    while i > seed_len {
        // dbg!(i);
        let n = get_n_for_index(seed_len, i);
        let max = triangular(n) + seed_len;
        i = n + max - i;
        // println!("n: {n}, max: {max}");
    }
    // dbg!(i);
    i
}

pub fn get_password(seed: &str, start_index: usize, length: usize) -> String {
    let seed_len = seed.chars().count();
    (start_index..start_index + length)
        .map(|index| seed.as_bytes()[get_source_index(seed_len, index) - 1] as char)
        .collect()
}
