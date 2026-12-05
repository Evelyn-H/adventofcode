use std::collections::HashSet;

use crate::solutions::day05a::Op;

pub fn solve(input: &str) -> String {
    let ops = input
        .split_whitespace()
        .map(str::parse::<Op>)
        .collect::<Result<Vec<Op>, anyhow::Error>>()
        .unwrap();

    // a helper to apply all our ops to a given value
    let we_need_to_go_deeper = |value: usize| ops.iter().map(move |op| op.apply_bounded(value));

    // we keep two sets for performance
    // one with all the possibilities we've found so far
    let mut possibilities: HashSet<usize> = HashSet::from([0]);
    // and one with just the ones we found last round
    let mut new: HashSet<usize> = HashSet::from([0]);

    // then we keep going as long as we keep finding new possibilities
    while !new.is_empty() {
        // and we only have to expand the new ones from last round, the rest would be wasted effort
        let found: HashSet<usize> = new.iter().flat_map(|v| we_need_to_go_deeper(*v)).collect();
        new = found.difference(&possibilities).copied().collect();
        // and then just add all the new ones to the total set
        for n in &new {
            possibilities.insert(*n);
        }
    }

    possibilities.into_iter().sum::<usize>().to_string()
}
