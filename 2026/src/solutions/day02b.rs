use std::collections::HashMap;

use itertools::Itertools;

const WAYPOINTS: &'static [char] = &['r', 'o', 'y', 'g', 'b', 'v']; // repeats
const LEN: usize = WAYPOINTS.len();

pub fn solve(input: &str) -> String {
    // for our own sanity and ease of modulo math, let's map all the chars to uints
    // the hashmap might be overkill here, could easily hardcode this,
    // but at least this way we can arbitrarily change the WAYPOINTS without breaking anything
    let lookup: HashMap<char, usize> = WAYPOINTS.iter().enumerate().map(|(i, &c)| (c, i)).collect();

    input
        .trim()
        .chars()
        .map(|i| lookup.get(&i).expect("invalid location"))
        // and then map the program into a count of each kind of waypoint
        .counts()
        .iter()
        // the order in which we wanna go though the kinds of waypoints is always the same.
        // 0 first (if it exists) cause that's the one we start at,
        // and then going backwards though the remaining ones to always maximise distance to the next one
        // for the sorting key we do a similar trick here to the distance calculation to ensure zero goes first
        // and then we subtract that all from MAX to sort in reverse. we could just negate it but it's a usize, so this will do
        .sorted_by_key(|(kind, _count)| usize::MAX - (LEN + ***kind - 1) % LEN)
        // now that we've got them all in order we just fold over them to calculate the total distance traveled
        .fold(0, |location, (next_kind, count)| {
            // first part of the distance calculation is the same as before, that's for moving to the new kind of waypoint
            // and then for all the remaining waypoints of that kind we take LEN steps
            location + (LEN + **next_kind - location % LEN - 1) % LEN + 1 + (*count - 1) * LEN
        })
        .to_string()
}
