use std::collections::HashMap;

const WAYPOINTS: &'static [char] = &['r', 'o', 'y', 'g', 'b', 'v']; // repeats
const LEN: usize = WAYPOINTS.len();

pub fn solve(input: &str) -> String {
    // for our own sanity and ease of modulo math, let's map all the chars to uints
    // the hashmap might be overkill here, could easily hardcode this,
    // but at least this way we can arbitrarily change the WAYPOINTS without breaking anything
    let lookup: HashMap<char, usize> = WAYPOINTS.iter().enumerate().map(|(i, &c)| (c, i)).collect();
    let program = input
        .trim()
        .chars()
        .map(|i| lookup.get(&i).expect("invalid location"));

    let distance = program.fold(0, |location, &target| {
        // mostly just a pile of modulo math,
        // tho the -1 +1 here is to ensure that it never returns 0 and instead returns LEN,
        // since if we're going to the same kind of waypoint we gotta move to the next one, not stay still
        location + (LEN + target - location % LEN - 1) % LEN + 1
    });

    distance.to_string()
}
