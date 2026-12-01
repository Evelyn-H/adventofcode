use std::collections::HashMap;

pub fn solve(input: &str) -> String {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for id in input.lines() {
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

    // tho honestly, not sure what the move is.
    // i could sort and then grab the first three, but that costs me a whole vec allocation and more sorting than is strictly necessary
    // the overhead of removing hashmap entries in my version is also def superfluous.
    // i suppose a manual fold call is the move, one iteration, no allocations. but that's such a pain...
    (gizmos * contraptions * apparatuses).to_string()
}
