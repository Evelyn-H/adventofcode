use std::{
    collections::{HashMap, HashSet},
    iter,
};

use itertools::Itertools;

use crate::solutions::day07a::Instruction;

// mostly a copy of 07a's find method, tho with some extra bits to avoid infinite loops
fn find(
    target: &str,
    instructions: &[Instruction],
    history: &[Instruction],
    dead_ends: &mut HashSet<Instruction>,
    known: &mut HashMap<String, (isize, isize)>,
) -> Option<(isize, isize)> {
    // early exit if we already know the answer
    if let Some(found) = known.get(target) {
        println!("{target} already known");
        return Some(*found);
    }

    // find all instructions for this target instead of assuming there's only one
    let matching_instructions = instructions
        .iter()
        .filter(|i| i.name() == target)
        .collect_vec();
    println!("looking for {target} with {matching_instructions:?}");

    let unexplored_instructions = matching_instructions
        .iter()
        .filter(|i| !history.contains(i))
        .collect_vec();
    println!("unexplored instructions: {unexplored_instructions:?}");

    if unexplored_instructions.is_empty() {
        dead_ends.insert(history.last().unwrap().clone());
        println!("dead ends: {dead_ends:?}");
    }

    let mut explore = |instruction: &Instruction| -> Option<(isize, isize)> {
        if dead_ends.contains(instruction) {
            println!("dead end skipped");
            return None;
        }
        // this is so expensive... so much cloning for this history management
        let history = history
            .iter()
            .chain(iter::once(instruction))
            .cloned()
            .collect_vec();

        let found = match instruction {
            Instruction::At { name: _, x, y } => Some((*x, *y)),
            Instruction::From {
                name: _,
                origin,
                x,
                y,
            } => {
                let origin_location = find(origin, instructions, &history, dead_ends, known);
                Some((origin_location?.0 + x, origin_location?.1 + y))
            }
            Instruction::Between { name: _, a, b } => {
                let a_location = find(a, instructions, &history, dead_ends, known);
                let b_location = find(b, instructions, &history, dead_ends, known);
                Some((
                    isize::midpoint(a_location?.0, b_location?.0),
                    isize::midpoint(a_location?.1, b_location?.1),
                ))
            }
            Instruction::Toss {
                name: _,
                origin,
                beyond,
            } => {
                let origin_location = find(origin, instructions, &history, dead_ends, known);
                let beyond_location = find(beyond, instructions, &history, dead_ends, known);
                Some((
                    origin_location?.0 + (beyond_location?.0 - origin_location?.0) * 2,
                    origin_location?.1 + (beyond_location?.1 - origin_location?.1) * 2,
                ))
            }
        };
        // println!("found {target} at {found:?}");
        if let Some(found) = found {
            known.insert(target.to_owned(), found);
        }
        found
    };

    let found = unexplored_instructions.iter().map(|i| explore(i));
    for f in found {
        if let Some(f) = f {
            return Some(f);
        }
    }
    None
}

pub fn solve(input: &str) -> String {
    let mut instructions = input
        .lines()
        .map(str::parse::<Instruction>)
        .collect::<Result<Vec<Instruction>, anyhow::Error>>()
        .unwrap();

    // they're being mean so we gotta do some shenanigans
    // we're gonna generate some artifical instructions here to make things simpler
    // tho once again they're being mean and this alone gets us into an infinite loop
    // so gotta make `find` a tad cleverer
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
    instructions.extend(artifical);

    println!("instructions: {instructions:?}");

    let mut dead_ends: HashSet<Instruction> = HashSet::new();
    let mut known: HashMap<String, (isize, isize)> = HashMap::new();

    let target = "X";
    let x_location = find(
        target,
        &instructions,
        &Vec::new(),
        &mut dead_ends,
        &mut known,
    )
    .unwrap();

    format!("{},{}", x_location.0, x_location.1)
}
