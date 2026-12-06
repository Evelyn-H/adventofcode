use std::collections::{HashMap, HashSet};

use itertools::Itertools;

pub fn solve(input: &str) -> String {
    // read out the connections as given in the input
    let connections: Vec<(usize, Vec<usize>)> = input
        .lines()
        .map(|line| {
            let (from, to) = line.split_once('-').unwrap();
            let targets = to.split(',').map(|t| t.trim().parse::<usize>().unwrap());
            (from.parse::<usize>().unwrap(), targets.collect_vec())
        })
        .collect_vec();

    // and then convert it into a nicer format where we just have a set of connections for each node
    // there might be a nicer way to do this, idk.
    let mut map: HashMap<usize, HashSet<usize>> = HashMap::new();
    for connection in connections {
        map.entry(connection.0).or_default().extend(&connection.1);
        for reverse in connection.1 {
            map.entry(reverse).or_default().insert(connection.0);
        }
    }

    // and then iteratively remove the border until we're left with just one element
    while map.len() > 1 {
        // get all the border nodes
        let border = map
            .iter()
            .filter(|n| n.1.len() < 4)
            .map(|node| *node.0)
            // sadly we have to collect here to avoid borrowing `map` for too long
            .collect_vec();

        // then remove all border nodes and any reference to them
        for node in border {
            for target in map.remove(&node).unwrap() {
                map.get_mut(&target).unwrap().remove(&node);
            }
        }
    }

    // lots of unwrapping all over the place here,
    // but assuming we're actually given a well formed fully connected grid as the assignment specifies we should be fine
    map.keys().next().unwrap().to_string()
}
