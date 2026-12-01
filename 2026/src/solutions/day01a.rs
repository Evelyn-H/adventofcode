use std::collections::HashMap;

pub fn solve(input: &str) -> String {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for id in input.split('\n') {
        *counts.entry(id).or_default() += 1;
    }

    let mut i_cant_hold_all_these_things = || -> usize {
        let (&id, _) = counts.iter().max_by(|a, b| a.1.cmp(b.1)).unwrap();
        counts.remove(id);
        id.parse::<usize>().unwrap()
    };

    // this is three iterations for what could be done in one,
    // but yknow i really don't feel like manually dragging along state for three max values in a reduce call
    // we can hide all our sins in the constants of our O(n)
    let gizmos = i_cant_hold_all_these_things();
    let contraptions = i_cant_hold_all_these_things();
    let apparatuses = i_cant_hold_all_these_things();

    (gizmos * contraptions * apparatuses).to_string()
}
