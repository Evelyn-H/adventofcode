use std::collections::{HashMap, HashSet};

use itertools::Itertools;

use crate::solutions::day07a::Instruction;

// i tried continuing with the recursive search approach here but it got real messy
// and i was perpetually trapped in infinite loops of various kinds
// so we're going the other direction, building up from the knowns
// rather than search down from the unknowns and branching forever
fn build(instructions: &[Instruction]) -> HashMap<&str, (isize, isize)> {
    let mut known: HashMap<&str, (isize, isize)> = HashMap::new();
    let mut remaining: HashSet<&Instruction> = HashSet::new();

    // first pass to process all the `At` instructions into known locations
    // and put the others in the remaining set
    for i in instructions {
        match i {
            Instruction::At { name, x, y } => {
                known.insert(name.as_str(), (*x, *y));
            }
            other => {
                remaining.insert(other);
            }
        }
    }

    // somewhat crude but let's see where it gets us
    while !remaining.is_empty() {
        // process whatever instructions we know all the dependencies of
        let solved = remaining
            .iter()
            .filter_map(|i| match i {
                Instruction::At { .. } => None,
                Instruction::From { name, origin, x, y } => {
                    let origin_location = known.get(origin.as_str());
                    Some((
                        *i,
                        name.as_str(),
                        (origin_location?.0 + x, origin_location?.1 + y),
                    ))
                }
                Instruction::Between { name, a, b } => {
                    let a_location = known.get(a.as_str());
                    let b_location = known.get(b.as_str());
                    Some((
                        *i,
                        name.as_str(),
                        (
                            isize::midpoint(a_location?.0, b_location?.0),
                            isize::midpoint(a_location?.1, b_location?.1),
                        ),
                    ))
                }
                Instruction::Toss {
                    name,
                    origin,
                    beyond,
                } => {
                    let origin_location = known.get(origin.as_str());
                    let beyond_location = known.get(beyond.as_str());
                    Some((
                        *i,
                        name.as_str(),
                        (
                            origin_location?.0 + (beyond_location?.0 - origin_location?.0) * 2,
                            origin_location?.1 + (beyond_location?.1 - origin_location?.1) * 2,
                        ),
                    ))
                }
            })
            .collect_vec();

        if solved.is_empty() {
            println!("warn! finished pass without any new solves");
            println!("remaining: {remaining:?}");
            return known;
        }

        for (i, name, location) in solved {
            println!("found {name} at {location:?}");
            known.insert(name, location);
            remaining.remove(i);
        }
    }

    known
}

pub fn solve(input: &str) -> String {
    let mut instructions = input
        .lines()
        .map(str::parse::<Instruction>)
        .collect::<Result<Vec<Instruction>, anyhow::Error>>()
        .unwrap();

    // they're being mean so we gotta do some shenanigans
    // we're gonna generate some artifical instructions here to give us more to work with
    let artifical = instructions
        .iter()
        .filter_map(|i| match i {
            Instruction::From { name, origin, x, y } => Some(vec![Instruction::From {
                name: origin.clone(),
                origin: name.clone(),
                x: -x,
                y: -y,
            }]),
            Instruction::Between { name, a, b } => Some(vec![
                Instruction::Toss {
                    name: a.clone(),
                    origin: b.clone(),
                    beyond: name.clone(),
                },
                Instruction::Toss {
                    name: b.clone(),
                    origin: a.clone(),
                    beyond: name.clone(),
                },
            ]),
            _ => None,
        })
        .flatten()
        .collect_vec();
    // and then add all the artifical instructions to the real instructions
    instructions.extend(artifical);
    // once we have those we can go a step further
    // (in fact we have to)
    let deduce_between = instructions.iter().filter_map(|i| match i {
        Instruction::At { .. } | Instruction::From { ..} | Instruction::Toss { .. } => None,
        Instruction::Between { name: target, a, b } => {
            // we only have to check in one direction cause we just added all the flipped version already
            let from_a = instructions.iter().find(|i| matches!(i, Instruction::From { name, origin, .. } if name == target && origin == a));
            let from_b = instructions.iter().find(|i| matches!(i, Instruction::From { name, origin, .. } if name == target && origin == b));
            
            if from_a.is_some() {
                println!("found between {i:?} and matching from {from_a:?}");
            }
            if from_b.is_some() {
                println!("found between {i:?} and matching from {from_b:?}");
            }

            Some(())
        },
    }).collect_vec();
    println!("{deduce_between:?}");

    // println!("instructions: {instructions:?}");
    // return "".to_string();

    let known = build(&instructions);

    let target = "X";
    let x_location = known.get(target).unwrap();

    format!("{},{}", x_location.0, x_location.1)
}
