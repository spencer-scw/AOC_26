use std::collections::{HashMap, HashSet};

use itertools::Itertools;

#[derive(Default, Debug)]
pub struct Location {
    pub(crate) coordinates: Option<(i64, i64)>,
    pub(crate) offset: Option<(String, (i64, i64))>,
    pub(crate) between: Option<(String, String)>,
    pub(crate) beyond: Option<(String, String)>,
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
                .offset
                .get_or_insert_with(|| (offset_name.into(), offset_coordinates));
            locations
                .entry(offset_name.into())
                .or_default()
                .offset
                .get_or_insert_with(|| {
                    (name.into(), (-offset_coordinates.0, -offset_coordinates.1))
                });
        } else if line.contains("between") {
            let mut words = line.split_whitespace();
            let left = words.next_back().unwrap();
            let right = words.nth_back(1).unwrap();

            locations
                .entry(name.into())
                .or_default()
                .between
                .get_or_insert_with(|| (left.into(), right.into()));
            locations
                .entry(left.into())
                .or_default()
                .beyond
                .get_or_insert_with(|| (right.into(), name.into()));
            locations
                .entry(right.into())
                .or_default()
                .beyond
                .get_or_insert_with(|| (left.into(), name.into()));
        }
    }

    locations
}

pub fn recursive_find_location(
    name: &str,
    locations: &HashMap<String, Location>,
    visited: &mut HashSet<String>,
) -> Option<(i64, i64)> {
    let location = locations.get(name).unwrap();
    if visited.contains(name) {
        return None;
    }
    visited.insert(name.into());
    if let Some(coordinates) = location.coordinates {
        return Some(coordinates);
    }
    if let Some((offset_name, offset_by)) = &location.offset
        && let Some(offset_coordinates) = recursive_find_location(offset_name, locations, visited)
    {
        return Some((
            offset_by.0 + offset_coordinates.0,
            offset_by.1 + offset_coordinates.1,
        ));
    }
    if let Some((left_name, right_name)) = &location.between
        && let Some(left_coordinates) = recursive_find_location(left_name, locations, visited)
        && let Some(right_coordinates) = recursive_find_location(right_name, locations, visited)
    {
        return Some((
            (left_coordinates.0 + right_coordinates.0) / 2,
            (left_coordinates.1 + right_coordinates.1) / 2,
        ));
    }
    if let Some((start_name, middle_name)) = &location.beyond
        && let Some(start_coordinates) = recursive_find_location(start_name, locations, visited)
        && let Some(middle_coordinates) = recursive_find_location(middle_name, locations, visited)
    {
        return Some((
            2 * middle_coordinates.0 - start_coordinates.0,
            2 * middle_coordinates.1 - start_coordinates.1,
        ));
    };
    None
}
