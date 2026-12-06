use itertools::Itertools;

pub fn buttons(input: &str) -> Vec<String> {
    input
        .trim()
        .split(' ')
        .map(|button| {
            button
                .chars()
                .dropping(1)
                .dropping_back(1)
                .collect::<String>()
        })
        .collect()
}

fn append(screen: i64, value: i64) -> i64 {
    format!("{screen}{value}").parse().unwrap()
}

fn replace(screen: i64, from: i64, to: i64) -> i64 {
    screen
        .to_string()
        .replace(&from.to_string(), &to.to_string())
        .parse()
        .unwrap()
}

fn octal(screen: i64) -> i64 {
    format!("{screen:o}").parse().unwrap()
}

fn backspace(screen: i64) -> i64 {
    screen
        .to_string()
        .chars()
        .dropping_back(1)
        .collect::<String>()
        .parse()
        .unwrap_or(0)
}

pub fn press_button(button: String, screen: i64) -> i64 {
    if button.chars().count() == 1 {
        append(screen, button.parse().unwrap())
    } else if button.starts_with('*') {
        screen * button.chars().nth(1).unwrap().to_digit(10).unwrap() as i64
    } else if button.starts_with('/') {
        screen / button.chars().nth(1).unwrap().to_digit(10).unwrap() as i64
    } else if button.find("->").is_some() {
        replace(
            screen,
            button.chars().next().unwrap().to_digit(10).unwrap() as i64,
            button.chars().nth(3).unwrap().to_digit(10).unwrap() as i64,
        )
    } else if button == "oct" {
        octal(screen)
    } else if button == "bksp" {
        backspace(screen)
    } else {
        panic!("Invalid button: [{button}]")
    }
}
