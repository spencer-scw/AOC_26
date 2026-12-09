use std::collections::{HashMap, HashSet};

use itertools::Itertools;

#[derive(Default, Debug)]
pub struct Offset {
    pub from: String,
    pub amount: (i64, i64),
}
#[derive(Default, Debug)]
pub struct Between {
    pub left: String,
    pub right: String,
}
#[derive(Default, Debug)]
pub struct Beyond {
    start: String,
    middle: String,
}

#[derive(Default, Debug)]
pub struct Location {
    pub(crate) coordinates: Option<(i64, i64)>,
    pub(crate) offsets: Vec<Offset>,
    pub(crate) betweens: Vec<Between>,
    pub(crate) beyonds: Vec<Beyond>,
}

pub fn parse_locations(input: &str) -> HashMap<String, Location> {
    let mut locations: HashMap<String, Location> = HashMap::new();

    for line in input.lines() {
        let name = line.split_whitespace().next().unwrap();

        if line.contains("at") {
            locations.entry(name.into()).or_default().coordinates = line
                .split_whitespace()
                .next_back()
                .unwrap()
                .split(',')
                .flat_map(str::parse::<i64>)
                .collect_tuple();
        } else if line.contains("from") {
            let offset_name = line.split_whitespace().next_back().unwrap();
            let offset_coordinates = line
                .split_whitespace()
                .nth(2)
                .unwrap()
                .split(',')
                .flat_map(str::parse::<i64>)
                .collect_tuple()
                .unwrap();

            locations
                .entry(name.into())
                .or_default()
                .offsets
                .push(Offset {
                    from: offset_name.into(),
                    amount: offset_coordinates,
                });
            locations.entry(offset_name.into()).or_default();
            // locations
            //     .entry(offset_name.into())
            //     .or_default()
            //     .offsets
            //     .push(Offset {
            //         from: name.into(),
            //         amount: (-offset_coordinates.0, -offset_coordinates.1),
            //     });
        } else if line.contains("between") {
            let mut words = line.split_whitespace();
            let left = words.next_back().unwrap();
            let right = words.nth_back(1).unwrap();

            locations
                .entry(name.into())
                .or_default()
                .betweens
                .push(Between {
                    left: left.into(),
                    right: right.into(),
                });
            locations.entry(left.into()).or_default();
            locations.entry(right.into()).or_default();
            // locations
            //     .entry(left.into())
            //     .or_default()
            //     .beyonds
            //     .push(Beyond {
            //         start: right.into(),
            //         middle: name.into(),
            //     });
            // locations
            //     .entry(right.into())
            //     .or_default()
            //     .beyonds
            //     .push(Beyond {
            //         start: left.into(),
            //         middle: name.into(),
            //     });
        }
    }

    locations
}

pub fn recursive_find_location(
    name: &str,
    locations: &HashMap<String, Location>,
    visited: &mut HashSet<String>,
    depth: usize,
) -> Option<(i64, i64)> {
    println!("{:width$}{name}", "", width = depth * 2);

    let location = locations.get(name).unwrap();
    println!("{:width$}{location:?}", "", width = depth * 2);
    if visited.contains(name) {
        println!("{:width$}visited", "", width = depth * 2);
        return None;
    }
    visited.insert(name.into());
    if let Some(coordinates) = location.coordinates {
        return Some(coordinates);
    }
    for offset in &location.offsets {
        if let Some(offset_coordinates) =
            recursive_find_location(&offset.from, locations, visited, depth + 1)
        {
            return Some((
                offset.amount.0 + offset_coordinates.0,
                offset.amount.1 + offset_coordinates.1,
            ));
        }
    }
    for between in &location.betweens {
        if let Some(left_coordinates) =
            recursive_find_location(&between.left, locations, visited, depth + 1)
            && let Some(right_coordinates) =
                recursive_find_location(&between.right, locations, visited, depth + 1)
        {
            return Some((
                (left_coordinates.0 + right_coordinates.0) / 2,
                (left_coordinates.1 + right_coordinates.1) / 2,
            ));
        }
    }
    for beyond in &location.beyonds {
        if let Some(start_coordinates) =
            recursive_find_location(&beyond.start, locations, visited, depth + 1)
            && let Some(middle_coordinates) =
                recursive_find_location(&beyond.middle, locations, visited, depth + 1)
        {
            return Some((
                2 * middle_coordinates.0 - start_coordinates.0,
                2 * middle_coordinates.1 - start_coordinates.1,
            ));
        };
    }
    println!("{:width$}out of ideas", "", width = depth * 2);
    None
}
