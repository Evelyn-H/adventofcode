use std::collections::HashMap;

use itertools::Itertools;

const WAYPOINTS: &'static [char] = &['r', 'o', 'y', 'g', 'b', 'v']; // repeats
const LEN: usize = WAYPOINTS.len();

pub fn solve(input: &str) -> String {
    // for our own sanity and ease of modulo math, let's map all the chars to uints
    // the hashmap might be overkill here, could easily hardcode this,
    // but at least this way we can arbitrarily change the WAYPOINTS without breaking anything
    let lookup: HashMap<char, usize> = WAYPOINTS.iter().enumerate().map(|(i, &c)| (c, i)).collect();
    let mut counts = input
        .trim()
        .chars()
        .map(|i| lookup.get(&i).expect("invalid location"))
        // and then map the program into a count of each kind of waypoint
        .counts();

    let distance = |location: usize, target: usize| {
        // mostly just a pile of modulo math,
        // tho the -1 +1 here is to ensure that it never returns 0 and instead returns LEN,
        // since if we're going to the same kind of waypoint we gotta move to the next one, not stay still
        (LEN + target - location % LEN - 1) % LEN + 1
    };

    // the order in which we wanna go though the kinds of waypoints is always the same.
    // 0 first (if it exists) cause that's the one we start at,
    // and then going backwards though the remaining ones to always maximise distance to the next one
    counts
        .iter()
        // similar trick here to the distance calculation
        // the (kind-1)%LEN ensures zero goes first, the +LEN just enures it doesn't go negative and change the mod semantics
        // and then we subtract that all from MAX to sort in reverse. we could just negate it but it's a usize, so this will do
        .sorted_by_key(|(kind, _count)| usize::MAX - (LEN + ***kind - 1) % LEN)
        // now that we've got them all in order we just fold over them to calculate the total distance traveled
        .fold(0, |location, (next_kind, count)| {
            // we take `distance` steps once and then for all the remaining waypoints of that kind we take LEN steps
            location + distance(location, **next_kind) + (*count - 1) * LEN
        })
        .to_string()
}
