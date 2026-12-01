use std::collections::HashMap;

pub fn solve(input: &str) -> String {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for id in input.lines() {
        *counts.entry(id).or_default() += 1;
    }

    let mut i_cant_hold_all_these_things = || -> usize {
        let (&id, _) = counts.iter().min_by(|a, b| a.1.cmp(b.1)).unwrap();
        let a = counts.remove(id);
        id.parse::<usize>().unwrap()
    };

    // this is three iterations for what could be done in one,
    // but yknow i really don't feel like manually dragging along state for three max values in a reduce call
    // we can hide all our sins in the constants of our O(n)
    let thingamabobs = i_cant_hold_all_these_things();
    let thingamajigs = i_cant_hold_all_these_things();
    let screws = i_cant_hold_all_these_things();

    (thingamabobs * thingamajigs * screws).to_string()
}
