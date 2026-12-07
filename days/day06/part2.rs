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

fn untangle(connections: &mut HashMap<usize, Vec<usize>>) -> HashMap<usize, (usize, usize)> {
    let mut grid = HashMap::new();
    let mut frontier = VecDeque::<usize>::new();
    let mut seen = HashSet::<usize>::new();

    let (first_id, first_connections) = connections
        .iter()
        .find(|(_, conns)| conns.len() == 2)
        .unwrap();

    grid.insert(*first_id, (0, 0));
    seen.insert(*first_id);

    let mut first_connections_iter = first_connections.iter();

    let bottom_index = first_connections_iter.next().unwrap();
    place_light(&mut grid, &mut frontier, &mut seen, bottom_index, (0, 1));

    let right_index = first_connections_iter.next().unwrap();
    place_light(&mut grid, &mut frontier, &mut seen, right_index, (1, 0));

    while let Some(lower_id) = frontier.pop_front() {
        let lower_connections = get_connections(connections, &seen, lower_id);
        let lower_position = grid[&lower_id];

        if let Some(upper_id) = frontier.front() {
            if lower_position.1 > 0 {
                let upper_connections = get_connections(connections, &seen, *upper_id);
                if let Some(lower_unique_id) =
                    lower_connections.difference(&upper_connections).next()
                {
                    let lower_unique_position = (lower_position.0, lower_position.1 + 1);
                    place_light(
                        &mut grid,
                        &mut frontier,
                        &mut seen,
                        lower_unique_id,
                        lower_unique_position,
                    );
                }
                if let Some(between_id) = lower_connections.intersection(&upper_connections).next()
                {
                    let between_position = (lower_position.0 + 1, lower_position.1);
                    place_light(
                        &mut grid,
                        &mut frontier,
                        &mut seen,
                        between_id,
                        between_position,
                    );
                }
            } else {
                if let Some(right_id) = lower_connections.iter().next() {
                    let right_position = (lower_position.0 + 1, lower_position.1);
                    place_light(
                        &mut grid,
                        &mut frontier,
                        &mut seen,
                        right_id,
                        right_position,
                    );
                }
            }
        }
    }

    let num_seen = seen.len();
    let total = connections.len();
    println!("saw {num_seen} of {total}");
    grid
}

fn get_connections(
    connections: &HashMap<usize, Vec<usize>>,
    seen: &HashSet<usize>,
    id: usize,
) -> HashSet<usize> {
    connections[&id]
        .iter()
        .copied()
        .filter(|conn| !seen.contains(conn))
        .collect()
}

fn place_light(
    grid: &mut HashMap<usize, (usize, usize)>,
    frontier: &mut VecDeque<usize>,
    seen: &mut HashSet<usize>,
    id: &usize,
    position: (usize, usize),
) {
    grid.insert(*id, position);
    frontier.push_back(*id);
    seen.insert(*id);
}

fn get_target_coordinates(
    grid: HashMap<usize, (usize, usize)>,
    target: usize,
    anchors: [(usize, (usize, usize)); 3],
) -> (usize, usize) {
    #[expect(non_snake_case)]
    let mut P = Mat3::ZERO;
    #[expect(non_snake_case)]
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

    #[expect(non_snake_case)]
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
    let mut connections: HashMap<usize, Vec<usize>> = HashMap::new();
    parse_connections(input, &mut connections);

    let grid = untangle(&mut connections);

    get_target_coordinates(grid, target, anchors)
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
