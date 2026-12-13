use core::fmt;
use std::collections::{HashMap, HashSet};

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
            Trace::Damaged => vec![],
        }
    }
}

#[derive(Default, Debug)]
pub struct Board {
    traces: HashMap<(i64, i64), Trace>,
    dimensions: (usize, usize),
    obstruction_count: usize,
    highlight: Option<(i64, i64)>,
}

impl Board {
    pub fn deduce_traces(&mut self) {
        loop {
            let mut to_add: HashMap<(i64, i64), Trace> = HashMap::new();
            for (location, trace) in self.traces.iter() {
                if trace != &Trace::Damaged {
                    continue;
                }
                let (mut open_directions, mut damaged_directions) =
                    self.check_neighbors(location, Vec::new());
                if open_directions.len() == 2 {
                    let new_trace = open_directions[0].combine(open_directions[1]).unwrap();
                    to_add.insert(*location, new_trace);
                } else if open_directions.len() + damaged_directions.len() == 2 {
                    open_directions.append(&mut damaged_directions);
                    let new_trace = open_directions[0].combine(open_directions[1]).unwrap();
                    to_add.insert(*location, new_trace);
                }
            }
            if to_add.is_empty() {
                break;
            }
            self.traces.extend(to_add.iter());
        }
    }

    fn check_neighbors(
        &self,
        location: &(i64, i64),
        from: Vec<Direction>,
    ) -> (Vec<Direction>, Vec<Direction>) {
        let mut directions = Vec::new();
        let mut damaged_traces = Vec::new();
        for direction in Direction::ALL.iter().filter(|&dir| !from.contains(dir)) {
            let neighbor_location = (
                location.0 + direction.amount().0,
                location.1 + direction.amount().1,
            );
            if let Some(&neighbor) = self.traces.get(&neighbor_location) {
                if neighbor.split().contains(&direction.reverse()) {
                    directions.push(*direction);
                }
                if neighbor == Trace::Damaged {
                    damaged_traces.push(*direction);
                }
            }
        }
        (directions, damaged_traces)
    }

    pub fn fill_circuit(&mut self) {
        let (first_position, first_trace) = self
            .traces
            .iter()
            .find(|&(_, t)| t != &Trace::Damaged)
            .unwrap();
        let mut visited = HashSet::new();
        let first_direction = first_trace.split().into_iter().next().unwrap();

        self.recursive_search(&mut visited, *first_position, first_direction);
    }

    fn recursive_search(
        &mut self,
        visited: &mut HashSet<(i64, i64)>,
        position: (i64, i64),
        from: Direction,
    ) -> bool {
        self.highlight = Some(position);
        println!("{visited:?}");
        std::io::stdin().read_line(&mut String::new()).unwrap();
        let trace = self.traces[&position];
        if trace != Trace::Damaged {
            if visited.contains(&position) {
                if visited.len() == self.dimensions.0 * self.dimensions.1 - self.obstruction_count {
                    return true;
                }
                return false;
            };

            let direction = trace.split().into_iter().find(|&dir| dir != from).unwrap();
            let next_position = (
                position.0 + direction.amount().0,
                position.1 + direction.amount().1,
            );
            visited.insert(position);
            if self.recursive_search(visited, next_position, direction.reverse()) {
                return true;
            } else {
                visited.remove(&position);
                return false;
            }
        }

        visited.insert(position);

        let (open_directions, damaged_directions) = self.check_neighbors(&position, vec![from]);
        if open_directions.len() > 1 {
            return false; // something else is supposed to go here, no T joints
        } else if open_directions.len() == 1 {
            let direction = open_directions[0];
            let new_trace = from.combine(direction).unwrap();
            self.traces.insert(position, new_trace);

            let neighbor_position = (
                position.0 + direction.amount().0,
                position.1 + direction.amount().1,
            );
            if self.recursive_search(visited, neighbor_position, direction.reverse()) {
                return true;
            };
        } else {
            for direction in damaged_directions {
                let new_trace = from.combine(direction).unwrap();
                self.traces.insert(position, new_trace);

                let neighbor_position = (
                    position.0 + direction.amount().0,
                    position.1 + direction.amount().1,
                );
                if self.recursive_search(visited, neighbor_position, direction.reverse()) {
                    return true;
                };
            }
        }

        self.traces.insert(position, Trace::Damaged);
        visited.remove(&position);
        false
    }
}

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for y in 0..self.dimensions.1 {
            for x in 0..self.dimensions.0 {
                let ch = match &self.traces.get(&(x as i64, y as i64)) {
                    Some(Trace::Damaged) => '.',
                    Some(Trace::UpDown) => '┃',
                    Some(Trace::LeftRight) => '━',
                    Some(Trace::DownRight) => '┏',
                    Some(Trace::DownLeft) => '┓',
                    Some(Trace::UpRight) => '┗',
                    Some(Trace::UpLeft) => '┛',
                    None => ' ',
                };
                if let Some(highlight) = self.highlight
                    && highlight == (x as i64, y as i64)
                {
                    write!(f, "\x1B[31m")?;
                }
                write!(f, "{ch}")?;
                write!(f, "\x1B[0m")?;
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
                _ => {
                    board.obstruction_count += 1;
                    None
                }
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
