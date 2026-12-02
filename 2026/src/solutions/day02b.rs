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

    let mut location = 0;

    while !counts.is_empty() {
        // find the next best waypoint to move to based on our current location
        let (&&next_kind, &count) = counts
            .iter()
            .max_by(|x, y| distance(location, **x.0).cmp(&distance(location, **y.0)))
            .unwrap(); // should be safe cause we know counts isn't empty
        // we take `distance` steps once and then for all the remaining waypoints of that kind we take LEN steps
        location += distance(location, next_kind) + (count - 1) * LEN;
        // and remove all the used waypoints
        counts.remove(&next_kind);
    }

    location.to_string()
}
