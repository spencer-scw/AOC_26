use std::collections::HashMap;

pub fn parse_connections(input: &str, connections: &mut HashMap<usize, Vec<usize>>) {
    for line in input.lines() {
        let mut lights = line
            .trim()
            .split(&['-', ','])
            .map(|light| light.parse().unwrap());
        let left = lights.next().unwrap();
        for right in lights {
            connections
                .entry(left)
                .and_modify(|e| e.push(right))
                .or_insert(vec![right]);
            connections
                .entry(right)
                .and_modify(|e| e.push(left))
                .or_insert(vec![left]);
        }
    }
}
