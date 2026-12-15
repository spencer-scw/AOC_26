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

#[derive(Default, Debug)]
pub struct Wire {
    ends: [(i64, i64); 2],
}

impl Wire {
    fn merge(&mut self, other: Wire) -> bool {
        if self.ends[0] == other.ends[0] {
            self.ends[1] = other.ends[0];
            true
        } else if self.ends[0] == other.ends[1] {
            self.ends[1] = other.ends[1];
            true
        } else if self.ends[1] == other.ends[0] {
            self.ends[0] = other.ends[0];
            true
        } else if self.ends[1] == other.ends[1] {
            self.ends[0] = other.ends[1];
            true
        } else {
            false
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
    pub fn deduce_traces(&mut self, obvious: bool, mut wires: Vec<Wire>) {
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
                } else if !obvious
                    && open_directions.len() == 1
                    && damaged_directions.len() == 2
                    && let Some(direction) = open_directions.first()
                {
                    let neighbor_wire_start_position = (
                        location.0 + direction.amount().0,
                        location.1 + direction.amount().1,
                    );
                    let neighbor_wire = wires
                        .iter_mut()
                        .find(|wire| wire.ends.contains(&neighbor_wire_start_position))
                        .unwrap();
                    let neighbor_wire_end_position = neighbor_wire
                        .ends
                        .iter()
                        .find(|&end| end != &neighbor_wire_start_position)
                        .unwrap();

                    for damaged_direction in damaged_directions {
                        let next_trace_position = (
                            location.0 + damaged_direction.amount().0,
                            location.1 + damaged_direction.amount().1,
                        );
                        let (next_trace_neighbor_directions, _) =
                            self.check_neighbors(&next_trace_position, vec![]);
                        let next_trace_neighbor_positions: Vec<(i64, i64)> =
                            next_trace_neighbor_directions
                                .iter()
                                .map(|direction| {
                                    (
                                        next_trace_position.0 + direction.amount().0,
                                        next_trace_position.1 + direction.amount().1,
                                    )
                                })
                                .collect();
                        if !next_trace_neighbor_positions.contains(neighbor_wire_end_position) {
                            let new_trace = direction.combine(damaged_direction).unwrap();
                            to_add.insert(*location, new_trace);
                        }
                    }
                    if to_add.len() != 1 {
                        to_add.clear();
                    } else {
                        *neighbor_wire = Wire {
                            ends: [*location, *neighbor_wire_end_position],
                        };
                    }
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

    pub fn flood(&self, location: &(i64, i64)) -> HashSet<(i64, i64)> {
        let mut damaged_traces = HashSet::new();
        loop {
            let mut new_count: usize = 0;
            for direction in Direction::ALL.iter() {
                let neighbor_location = (
                    location.0 + direction.amount().0,
                    location.1 + direction.amount().1,
                );
                if let Some(&neighbor) = self.traces.get(&neighbor_location)
                    && neighbor == Trace::Damaged
                    && damaged_traces.insert(neighbor_location)
                {
                    new_count += 1;
                }
            }
            if new_count == 0 {
                break;
            }
        }
        damaged_traces
    }

    pub fn get_wires_and_kernels(&mut self) -> (Vec<Wire>, Vec<HashSet<(i64, i64)>>) {
        let mut wires = Vec::new();
        let mut kernels = Vec::new();
        let mut seen: HashSet<(i64, i64)> = HashSet::new();

        for (position, trace) in &self.traces {
            if seen.insert(*position) {
                if trace == &Trace::Damaged {
                    let kernel = self.flood(position);
                    seen.extend(&kernel);
                    kernels.push(kernel);
                } else {
                    let mut wire = Wire {
                        ends: [(0, 0), (0, 0)],
                    };
                    for (i, direction) in trace.split().iter().enumerate() {
                        let mut curr_position = *position;
                        seen.insert(curr_position);

                        loop {
                            let next_position = (
                                curr_position.0 + direction.amount().0,
                                curr_position.1 + direction.amount().1,
                            );
                            let next_trace = self.traces[&curr_position];
                            if next_trace == Trace::Damaged {
                                wire.ends[i] = curr_position;
                                break;
                            }
                            curr_position = next_position;
                        }
                    }
                    wires.push(wire);
                }
            }
        }

        (wires, kernels)
    }

    // pub fn fill_circuit(&mut self) {
    //     let (mut wires, mut kernels) = self.get_wires_and_kernels();
    //     loop {
    //         for kernel in &kernels {
    //             self.fill_kernel(wires, kernel);
    //             // TODO: make this compile, build up a group of "remaining kernels" to set as the value of kernels
    //             // for the next iteration
    //         }
    //         if kernels.len() == 0 {
    //             break;
    //         }
    //     }
    // }

    // pub fn fill_kernel(&mut self, mut wires: Vec<Wire>, kernel: HashSet<(i64, i64)>) -> bool {
    //     // This probably needs recursion or some other way to explore the whole decision tree
    //     // to fill the kernel. I need to confirm that there is only one valid solution to the kernel.
    //     // Prune the tree when a broken wire has no possible connections, or when it's forced to connect
    //     // with a wire that would form a loop.
    // }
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
