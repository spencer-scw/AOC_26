use std::collections::HashSet;

fn print_barcode(instructions: &str, length: usize) -> String {
    let num_instructions = instructions.chars().count();
    let repeats = length.div_ceil(num_instructions);
    let mut barcode = instructions.repeat(repeats);
    barcode.truncate(length);
    barcode
}

fn check_barcode_compatibility(
    damaged_barcode: &str,  // ?rv
    proposed_barcode: &str, // ?r?
    repeat_length: usize,
) -> bool {
    for i in 0..damaged_barcode.chars().count() {
        let damaged_char = damaged_barcode.as_bytes()[i] as char;
        let proposed_char = proposed_barcode.as_bytes()[i] as char;
        if (proposed_char == '?') != (damaged_char == '?') {
            let pattern_chars: HashSet<char> = damaged_barcode
                .chars()
                .skip(i % repeat_length)
                .step_by(repeat_length)
                .collect();
            if pattern_chars.len() > 2 {
                return false;
            }
        } else if proposed_char != damaged_char {
            return false;
        }
    }
    true
}

pub fn find_optimal_instructions(damaged_barcode: &str) -> String {
    let barcode_length = damaged_barcode.chars().count();
    let mut substring = String::new();
    for next_char in damaged_barcode.chars() {
        substring.push(next_char);
        let proposed_barcode = print_barcode(&substring, barcode_length);
        if check_barcode_compatibility(
            damaged_barcode,
            &proposed_barcode,
            substring.chars().count(),
        ) {
            break;
        }
    }
    substring
}
