use std::collections::HashMap;

pub fn solve(input: &str) -> String {
    let mut counts: HashMap<usize, usize> = HashMap::new();
    for id in input.lines().map(|line| line.parse::<usize>().unwrap()) {
        *counts.entry(id).or_default() += 1;
    }

    // ok just one iteration this time. and no deleting hashmap entries.

    let mut crates = counts.iter();
    // to avoid Options everywhere we just prefill these with the first three and then iterate over the rest
    let mut thingamabobs: (&usize, &usize) = crates.next().unwrap();
    let mut thingamajigs: (&usize, &usize) = crates.next().unwrap();
    let mut screws: (&usize, &usize) = crates.next().unwrap();

    for candidate in crates {
        // cursed conditionals
        // tho basically we're just checking which of the three is highest and then if that one is higher than the candidate
        // if so, swap it out
        if thingamabobs.1 >= thingamajigs.1
            && thingamabobs.1 >= screws.1
            && candidate.1 < thingamabobs.1
        {
            thingamabobs = candidate;
        } else if thingamajigs.1 >= thingamabobs.1
            && thingamajigs.1 >= screws.1
            && candidate.1 < thingamajigs.1
        {
            thingamajigs = candidate;
        } else if screws.1 >= thingamabobs.1 && screws.1 >= thingamajigs.1 && candidate.1 < screws.1
        {
            screws = candidate;
        }
    }

    // all that effort, and upon benchmarking this is basically still the same as my first solution, if not a touch slower.
    // it might scale better tho asymptotically. i think...

    (thingamabobs.0 * thingamajigs.0 * screws.0).to_string()
}
