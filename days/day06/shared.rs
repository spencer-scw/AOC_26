use std::collections::HashMap;

pub fn parse_connections(input: &str) -> HashMap<usize, Vec<usize>> {
    let mut connections: HashMap<usize, Vec<usize>> = HashMap::new();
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
    connections
}
