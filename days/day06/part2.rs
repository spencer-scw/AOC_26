mod shared;
use crate::shared::parse_connections;
use glam::Mat3;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    time::Instant,
};
use utils::report_time;

fn main() {
    let input = include_str!("input.txt");

    let timer = Instant::now();

    #[rustfmt::skip]
    let anchors = [
        (1, (47, 30)),
        (2, (29, 59)),
        (3, (56, 35))
    ];
    let target = 2026;

    let solution = solve(input, target, anchors);

    report_time(timer);

    println!("{solution:?}");
}

fn untangle(connections: &HashMap<usize, Vec<usize>>) -> HashMap<usize, (usize, usize)> {
    let mut state = UntangleState {
        grid: HashMap::new(),
        frontier: VecDeque::new(),
    };

    let (first_id, first_connections) = connections
        .iter()
        .find(|(_, conns)| conns.len() == 2)
        .unwrap();

    state.grid.insert(*first_id, (0, 0));

    let mut first_connections_iter = first_connections.iter();

    let bottom_index = first_connections_iter.next().unwrap();
    state.place_light(*bottom_index, (0, 1));

    let right_index = first_connections_iter.next().unwrap();
    state.place_light(*right_index, (1, 0));

    while let Some(lower_id) = state.frontier.pop_front() {
        let lower_connections = get_connections(connections, &state.grid, lower_id);
        let lower_position = state.grid[&lower_id];

        if let Some(upper_id) = state.frontier.front() {
            if lower_position.1 > 0 {
                let upper_connections = get_connections(connections, &state.grid, *upper_id);
                if let Some(lower_unique_id) = lower_connections
                    .difference(&upper_connections)
                    .copied()
                    .next()
                {
                    let lower_unique_position = (lower_position.0, lower_position.1 + 1);
                    state.place_light(lower_unique_id, lower_unique_position);
                }
                if let Some(between_id) = lower_connections
                    .intersection(&upper_connections)
                    .copied()
                    .next()
                {
                    let between_position = (lower_position.0 + 1, lower_position.1);
                    state.place_light(between_id, between_position);
                }
            } else if let Some(right_id) = lower_connections.iter().copied().next() {
                let right_position = (lower_position.0 + 1, lower_position.1);
                state.place_light(right_id, right_position);
            }
        }
    }

    state.grid
}

fn get_connections(
    connections: &HashMap<usize, Vec<usize>>,
    grid: &HashMap<usize, (usize, usize)>,
    id: usize,
) -> HashSet<usize> {
    connections[&id]
        .iter()
        .copied()
        .filter(|conn| !grid.contains_key(conn))
        .collect()
}

struct UntangleState {
    grid: HashMap<usize, (usize, usize)>,
    frontier: VecDeque<usize>,
}

impl UntangleState {
    fn place_light(&mut self, id: usize, position: (usize, usize)) {
        self.grid.insert(id, position);
        self.frontier.push_back(id);
    }
}

#[expect(non_snake_case)]
fn get_target_coordinates(
    grid: &HashMap<usize, (usize, usize)>,
    target: usize,
    anchors: [(usize, (usize, usize)); 3],
) -> (usize, usize) {
    let mut P = Mat3::ZERO;
    let mut Q = Mat3::ZERO;

    for (i, (start, (end_x, end_y))) in anchors.iter().enumerate() {
        let (start_x, start_y) = grid[start];
        P.col_mut(i)[0] = start_x as f32;
        P.col_mut(i)[1] = start_y as f32;
        P.col_mut(i)[2] = 1_f32;
        Q.col_mut(i)[0] = *end_x as f32;
        Q.col_mut(i)[1] = *end_y as f32;
        Q.col_mut(i)[2] = 1_f32;
    }

    let (target_x, target_y) = grid[&target];

    let M = Q * P.inverse();
    M.transform_point2(glam::Vec2 {
        x: target_x as f32,
        y: (target_y as f32),
    })
    .round()
    .as_usizevec2()
    .into()
}

fn solve(input: &str, target: usize, anchors: [(usize, (usize, usize)); 3]) -> (usize, usize) {
    let connections = parse_connections(input);

    let grid = untangle(&connections);

    get_target_coordinates(&grid, target, anchors)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solves_the_example() {
        let input = include_str!("test.txt");
        let target = 7;

        #[rustfmt::skip]
        let anchors = [
            (1, (11, 20)),
            (2, (10, 22)),
            (3, (12, 20))
        ];

        assert_eq!(solve(input, target, anchors), (12, 22));
    }
}
