use core::fmt;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    const fn amount(self) -> (i64, i64) {
        match self {
            Direction::Up => (0, -1),
            Direction::Down => (0, 1),
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
        }
    }

    const ALL: [Direction; 4] = [Self::Up, Self::Down, Self::Left, Self::Right];

    const fn combine(self, other: Direction) -> Option<Trace> {
        match self {
            Self::Up => match other {
                Self::Down => Some(Trace::UpDown),
                Self::Right => Some(Trace::UpRight),
                Self::Left => Some(Trace::UpLeft),
                _ => None,
            },
            Self::Down => match other {
                Self::Up => Some(Trace::UpDown),
                Self::Right => Some(Trace::DownRight),
                Self::Left => Some(Trace::DownLeft),
                _ => None,
            },
            Self::Left => match other {
                Self::Up => Some(Trace::UpLeft),
                Self::Down => Some(Trace::DownLeft),
                Self::Right => Some(Trace::LeftRight),
                _ => None,
            },
            Self::Right => match other {
                Self::Up => Some(Trace::UpRight),
                Self::Down => Some(Trace::DownRight),
                Self::Left => Some(Trace::LeftRight),
                _ => None,
            },
        }
    }

    const fn reverse(self) -> Self {
        match self {
            Self::Up => Self::Down,
            Self::Down => Self::Up,
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trace {
    UpDown,
    LeftRight,
    DownRight,
    DownLeft,
    UpRight,
    UpLeft,
    Damaged,
}

impl Trace {
    fn split(self) -> Vec<Direction> {
        match self {
            Trace::UpDown => vec![Direction::Up, Direction::Down],
            Trace::LeftRight => vec![Direction::Left, Direction::Right],
            Trace::DownRight => vec![Direction::Down, Direction::Right],
            Trace::DownLeft => vec![Direction::Down, Direction::Left],
            Trace::UpRight => vec![Direction::Up, Direction::Right],
            Trace::UpLeft => vec![Direction::Up, Direction::Left],
            Trace::Damaged => Direction::ALL.to_vec(),
        }
    }
}

#[derive(Default, Debug)]
pub struct Board {
    traces: HashMap<(i64, i64), Trace>,
    dimensions: (usize, usize),
}

impl Board {
    pub fn deduce_traces(&mut self) {
        loop {
            let mut to_add: HashMap<(i64, i64), Trace> = HashMap::new();
            for (location, trace) in self.traces.iter() {
                if trace != &Trace::Damaged {
                    continue;
                }
                let open_directions = self.check_neighbors(location);
                if open_directions.len() == 2 {
                    let new_trace = open_directions[0].combine(open_directions[1]).unwrap();
                    to_add.insert(*location, new_trace);
                }
            }
            if to_add.is_empty() {
                break;
            }
            self.traces.extend(to_add.iter());
            println!("{self}");
        }
    }

    fn check_neighbors(&self, location: &(i64, i64)) -> Vec<Direction> {
        let mut directions = Vec::new();
        for direction in Direction::ALL {
            let neighbor_location = (
                location.0 + direction.amount().0,
                location.1 + direction.amount().1,
            );
            if let Some(&neighbor) = self.traces.get(&neighbor_location)
                && neighbor.split().contains(&direction.reverse())
            {
                directions.push(direction);
                // TODO: this doesn't work because exactly 2 directions is supposed to get filled, and right now I show all 4 for a damaged instead of none.
                // It should be where it checks how many connections, if > 2 it's impossible, if == 2, we know what to do, if < 2 we see if there's exactly
                // enough damaged to make 2 (1+1 or 0+2). This function will probably return a set of directions that have damaged, and a set of directions
                // that have connecitons, and the deduce_traces function will handle the above logic.
            }
        }
        directions
    }
}

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for y in 0..self.dimensions.1 {
            for x in 0..self.dimensions.0 {
                let ch = match &self.traces.get(&(x as i64, y as i64)) {
                    Some(Trace::Damaged) => '.',
                    Some(Trace::UpDown) => '|',
                    Some(Trace::LeftRight) => '-',
                    Some(Trace::DownRight) => 'F',
                    Some(Trace::DownLeft) => '7',
                    Some(Trace::UpRight) => 'L',
                    Some(Trace::UpLeft) => 'J',
                    None => '#',
                };
                write!(f, "{ch}")?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

pub fn parse(input: &str) -> Board {
    // let mut board = Board::default();
    let mut board = Board {
        dimensions: (
            input.lines().next().unwrap().chars().count(),
            input.lines().count(),
        ),
        ..Default::default()
    };

    for (y, line) in input.lines().enumerate().map(|(y, line)| (y as i64, line)) {
        for (x, ch) in line.chars().enumerate().map(|(x, ch)| (x as i64, ch)) {
            match ch {
                '.' => board.traces.insert((x, y), Trace::Damaged),
                '|' => board.traces.insert((x, y), Trace::UpDown),
                '-' => board.traces.insert((x, y), Trace::LeftRight),
                'F' => board.traces.insert((x, y), Trace::DownRight),
                '7' => board.traces.insert((x, y), Trace::DownLeft),
                'L' => board.traces.insert((x, y), Trace::UpRight),
                'J' => board.traces.insert((x, y), Trace::UpLeft),
                _ => None,
            };
        }
    }
    board
}

pub fn print_time(board: &Board) -> usize {
    let mut total = 0;
    for ((x, y), connections) in &board.traces {
        let base_time = match connections {
            Trace::Damaged => 0,
            Trace::UpDown => 2,
            Trace::LeftRight => 3,
            Trace::DownRight => 5,
            Trace::DownLeft => 7,
            Trace::UpRight => 11,
            Trace::UpLeft => 13,
        };
        total += base_time * (1 + y + x * 1000);
    }
    total as usize
}

#[cfg(test)]
mod tests {
    use indoc::indoc;

    use super::*;

    #[test]
    fn measures_print_time() {
        let tiny = indoc! {"
            F-7
            |#|
            L-J
            "};
        assert_eq!(print_time(&parse(tiny)), 50104);
    }
}
