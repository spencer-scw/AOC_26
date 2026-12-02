pub fn index_of_color(color: char) -> Option<i64> {
    match color {
        'r' => Some(6),
        'o' => Some(1),
        'y' => Some(2),
        'g' => Some(3),
        'b' => Some(4),
        'v' => Some(5),
        _ => None,
    }
}

pub fn length_of_program(input: &str) -> i64 {
    let mut total: i64 = 0;
    let mut prev: i64 = 0;
    for color in input.trim().chars() {
        let curr = index_of_color(color).unwrap_or_else(|| panic!("unknown color: {color:?}"));
        let distance = (curr - prev).rem_euclid(6);
        total += if distance == 0 { 6 } else { distance };
        prev = curr;
    }
    total
}
