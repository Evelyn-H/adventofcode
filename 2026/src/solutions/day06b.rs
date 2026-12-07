use std::collections::{HashMap, HashSet};

use itertools::{Itertools, iproduct};

#[derive(Debug, Clone, Eq, PartialEq, Hash, Copy)]
struct Point {
    x: usize,
    y: usize,
}

pub fn solve(input: &str) -> String {
    // read out the connections as given in the input
    let connections: Vec<(usize, Vec<usize>)> = input
        .lines()
        .map(|line| {
            let (from, to) = line.split_once('-').unwrap();
            let targets = to.split(',').map(|t| t.trim().parse::<usize>().unwrap());
            (from.parse::<usize>().unwrap(), targets.collect_vec())
        })
        .collect_vec();

    // and then convert it into a nicer format where we just have a set of connections for each node
    // there might be a nicer way to do this, idk.
    let mut map: HashMap<usize, HashSet<usize>> = HashMap::new();
    for connection in connections {
        map.entry(connection.0).or_default().extend(&connection.1);
        for reverse in connection.1 {
            map.entry(reverse).or_default().insert(connection.0);
        }
    }

    // and now we construct the grid
    // or rather, _a_ grid. it could still be rotated or flipped at this point
    // but we'll deal with that later
    let size = f32::sqrt(map.len() as f32) as usize;
    let mut grid: Vec<Vec<usize>> = (0..size)
        .map(|_| (0..size).map(|_| 0).collect_vec())
        .collect_vec();

    // first find the 4 corners
    let corners = map.iter().filter(|n| n.1.len() == 2).collect_vec();
    // then arbitrarily pick one to start with
    let start = *corners[0].0;
    grid[0][0] = start;
    // println!("started with {start}");

    // and also arbitrarily place its neighbors.
    // once this is done there's no more ambiguity left
    let mut start_neighbors = map[&start].iter();
    grid[0][1] = *start_neighbors.next().unwrap();
    grid[1][0] = *start_neighbors.next().unwrap();
    // println!("with {} to the right and {} below", grid[1][0], grid[0][1]);

    // keep track of open spots next to nodes we've placed
    // initialised with the three spots next to the three starting nodes we placed
    let mut open: HashSet<Point> = HashSet::new();
    open.insert(Point { x: 2, y: 0 });
    open.insert(Point { x: 1, y: 1 });
    open.insert(Point { x: 0, y: 2 });
    // and also a set of all the nodes we're done placing
    let mut done: HashSet<Point> = HashSet::new();
    done.insert(Point { x: 0, y: 0 });
    done.insert(Point { x: 1, y: 0 });
    done.insert(Point { x: 1, y: 1 });

    // and we also gotta remove any references to placed nodes
    // so we can whittle down the remaining unplaced neighbors for a given spot
    let clear_references = |map: &mut HashMap<usize, HashSet<usize>>, node: usize| {
        for neighbors in map.values_mut() {
            neighbors.remove(&node);
        }
    };
    clear_references(&mut map, start);
    clear_references(&mut map, grid[0][1]);
    clear_references(&mut map, grid[1][0]);

    let get_possibilities = |map: &HashMap<usize, HashSet<usize>>,
                             grid: &Vec<Vec<usize>>,
                             open: &Point|
     -> (Vec<usize>, Option<usize>, Option<usize>) {
        let left = grid
            .get(open.x - 1)
            .and_then(|g| g.get(open.y))
            .unwrap_or(&0);
        let top = grid
            .get(open.x)
            .and_then(|g| g.get(open.y - 1))
            .unwrap_or(&0);

        // println!("left {left}, top {top}");

        let left_n = map.get(left);
        let top_n = map.get(top);
        match (left_n, top_n) {
            (None, None) => todo!(),
            (None, Some(top_n)) => (top_n.iter().copied().collect_vec(), None, Some(*top)),

            (Some(left_n), None) => (left_n.iter().copied().collect_vec(), Some(*left), None),
            (Some(left_n), Some(top_n)) => (
                left_n.intersection(top_n).copied().collect_vec(),
                Some(*left),
                Some(*top),
            ),
        }
    };

    // now we're off to the races
    let pop_next = |open: &mut HashSet<Point>,
                    map: &HashMap<usize, HashSet<usize>>,
                    grid: &Vec<Vec<usize>>|
     -> Option<Point> {
        let next = open
            .iter()
            .min_by(|a, b| {
                get_possibilities(map, grid, a)
                    .0
                    .len()
                    .cmp(&get_possibilities(map, grid, b).0.len())
            })
            .copied();

        if let Some(next) = next {
            open.take(&next)
        } else {
            None
        }
    };
    while let Some(next) = pop_next(&mut open, &map, &grid) {
        // println!("popped {next:?}");
        // find the intersection of remaining neighbors of the neigbors
        let (possibilities, top, left) = get_possibilities(&map, &grid, &next);
        if possibilities.len() > 1 {
            println!("error: more than one to place found: {possibilities:?}");
        }
        let to_place = possibilities[0];
        // println!("to place {to_place}");

        // place it
        grid[next.x][next.y] = to_place;
        done.insert(next);

        // and remove from neightbor lists
        clear_references(&mut map, to_place);
        if let Some(left) = left {
            map.get_mut(&left).unwrap().remove(&to_place);
        }
        if let Some(top) = top {
            map.get_mut(&top).unwrap().remove(&to_place);
        }

        // push new open neighbors
        let right = Point {
            x: next.x + 1,
            y: next.y,
        };
        if right.x < size && !done.contains(&right) {
            open.insert(right);
        }
        let below = Point {
            x: next.x,
            y: next.y + 1,
        };
        if below.y < size && !done.contains(&below) {
            open.insert(below);
        }
    }

    // println!("grid: {grid:?}");

    // oh boy, now we have a grid!!
    // quel effort...

    // given by the assignment:
    // light 1 is at (47, 30)
    // light 2 is at (29, 59)
    // light 3 is at (56, 35)
    //
    // we want: coordinates of light 2026

    // lil helper to find the coords of a given point under a given set of transformations
    let find_coord =
        |node: usize, rotate: bool, flip_x: bool, flip_y: bool| -> Option<(usize, usize)> {
            for x in 0..size {
                for y in 0..size {
                    let mut trans_x = x;
                    let mut trans_y = y;
                    if rotate {
                        std::mem::swap(&mut trans_x, &mut trans_y);
                    }
                    if flip_x {
                        trans_x = size - trans_x - 1;
                    }
                    if flip_y {
                        trans_y = size - trans_y - 1;
                    }
                    if grid[trans_x][trans_y] == node {
                        return Some((x, y));
                    }
                }
            }
            None
        };

    // we're not gonna try to be too clever about this, just try all the symmetries
    // and whichever one makes the offsets the same for all three points is the right one

    // neat iteration trick from: https://stackoverflow.com/a/65297217
    const FT: &[bool; 2] = &[false, true];
    for (&rotate, &flip_x, &flip_y) in iproduct!(FT, FT, FT) {
        // println!("{rotate} {flip_x} {flip_y}");
        let (x_1, y_1) = find_coord(1, rotate, flip_x, flip_y).unwrap();
        // println!("coords for 1: {x_1}, {y_1}");
        // println!("offset: {}, {}", 47 - x_1, 30 - y_1);
        let (x_2, y_2) = find_coord(2, rotate, flip_x, flip_y).unwrap();
        // println!("coords for 2: {x_2}, {y_2}");
        // println!("offset: {}, {}", 29 - x_2, 59 - y_2);
        let (x_3, y_3) = find_coord(3, rotate, flip_x, flip_y).unwrap();
        // println!("coords for 3: {x_3}, {y_3}");
        // println!("offset: {}, {}", 56 - x_3, 35 - y_3);

        // if the offsets are the same for all the points
        // then we know we've found the right transformation
        if 47 - x_1 == 29 - x_2
            && 30 - y_1 == 59 - y_2
            && 29 - x_2 == 56 - x_3
            && 59 - y_2 == 35 - y_3
        {
            // println!("we did it boys!");
            // grab the coords for 2026 in the current transformation
            let (x_2026, y_2026) = find_coord(2026, rotate, flip_x, flip_y).unwrap();
            // add the offset and we should be golden!
            return format!("{},{}", x_2026 + 47 - x_1, y_2026 + 30 - y_1);

            // despite our sloppiness and many allocations all over the place in this solution
            // we're still getting in at about ~100ms for a solve, so i'll call that good enough
        }
    }
    unreachable!("in theory...")
}

// an older attempt that didn't end up working out
// but i thought it was cute, so left here for your curiosity
// (and because i couldn't get msyelf to just delete it all)

// #[derive(Debug, Clone, Eq, PartialEq)]
// struct Distance {
//     distance: usize,
//     position: usize,
// }

// // impl `Ord` so we can have our priority queue sort shortest-first
// impl Ord for Distance {
//     fn cmp(&self, other: &Self) -> Ordering {
//         other
//             .distance
//             .cmp(&self.distance)
//             // and then as a deterministic tie-breaker
//             .then_with(|| self.position.cmp(&other.position))
//     }
// }

// // also gotta impl this cause rust says so
// impl PartialOrd for Distance {
//     fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
//         Some(self.cmp(other))
//     }
// }

// // basic dijkstra's search
// // A* would be stricly better here but that's mode effort and our map isn't that big :p
// fn distance(map: &HashMap<usize, HashSet<usize>>, from: usize, to: usize) -> usize {
//     let mut queue = BinaryHeap::new();
//     // hashmap with helper to lazily initialise new entries with max distance
//     let mut distance_map: HashMap<usize, usize> = HashMap::new();

//     // starting point
//     distance_map.insert(from, 0);
//     queue.push(Distance {
//         distance: 0,
//         position: from,
//     });

//     // keep going through the queue shortest distance first
//     while let Some(d) = queue.pop() {
//         // skip if we already found a shofter path here
//         if d.distance > *distance_map.entry(d.position).or_insert(usize::MAX) {
//             continue;
//         }

//         // check all neighbors
//         for edge in map.get(&d.position).unwrap() {
//             let next = Distance {
//                 distance: d.distance + 1,
//                 position: *edge,
//             };

//             // update best-known distance and push it on the stack
//             if next.distance < *distance_map.entry(next.position).or_insert(usize::MAX) {
//                 *distance_map.entry(next.position).or_insert(usize::MAX) = next.distance;
//                 queue.push(next);
//             }
//         }
//     }

//     *distance_map.get(&to).unwrap()
// }

// pub fn solve(input: &str) -> String {
//     // read out the connections as given in the input
//     let connections: Vec<(usize, Vec<usize>)> = input
//         .lines()
//         .map(|line| {
//             let (from, to) = line.split_once('-').unwrap();
//             let targets = to.split(',').map(|t| t.trim().parse::<usize>().unwrap());
//             (from.parse::<usize>().unwrap(), targets.collect_vec())
//         })
//         .collect_vec();

//     // and then convert it into a nicer format where we just have a set of connections for each node
//     // there might be a nicer way to do this, idk.
//     let mut map: HashMap<usize, HashSet<usize>> = HashMap::new();
//     for connection in connections {
//         map.entry(connection.0).or_default().extend(&connection.1);
//         for reverse in connection.1 {
//             map.entry(reverse).or_default().insert(connection.0);
//         }
//     }

//     // there's a better way to do the trilateration here
//     // you can set up some equations and solve them but it's a mess
//     // it's not quite the normal circular trilateration since we're dealing with manhattan distances here
//     // so instead we're brute forcing it. thankfully there's not that much force needed.
//     // helper to iterate over all coords a given distance away from some point
//     let all_coords_at_distance = |distance: usize, x: isize, y: isize| {
//         let mut coords: HashSet<(isize, isize)> = HashSet::with_capacity(distance * 4 + 1);
//         // we're basically just going through all the (i, j) pairs where i + j = distance
//         for i in 0..=distance.cast_signed() {
//             let j = distance.cast_signed() - i;
//             // and then taking that (i, j) offset and applying it in all four directions
//             coords.insert((x + j, y + i));
//             coords.insert((x + j, y - i));
//             coords.insert((x - j, y + i));
//             coords.insert((x - j, y - i));
//         }
//         coords
//     };

//     // println!("{:?}", all_coords_at_distance(3, 0, 0));

//     // given by the assignment:
//     // light 1 is at (47, 30)
//     // light 2 is at (29, 59)
//     // light 3 is at (56, 35)
//     //
//     // we want: coordinates of light 2026

//     println!("from 1 to 2026: {}", distance(&map, 1, 2026));
//     println!("from 2 to 2026: {}", distance(&map, 2, 2026));
//     println!("from 3 to 2026: {}", distance(&map, 3, 2026));

//     // now that we have that, we can just generate three sets of candidates, one for each point we know the coords of
//     // and then find the intersection of those sets to get our answer
//     // first one is mutable so we can filter down the intersection without copying
//     // (if using the `intersection` method we'd have to create a new hashset for the intermediary result)
//     let mut candidates_1 = all_coords_at_distance(distance(&map, 1, 2026), 47, 30);
//     let candidates_2 = all_coords_at_distance(distance(&map, 2, 2026), 29, 59);
//     let candidates_3 = all_coords_at_distance(distance(&map, 3, 2026), 56, 35);
//     // filter down...
//     candidates_1.retain(|c| candidates_2.contains(c));
//     candidates_1.retain(|c| candidates_3.contains(c));
//     // and then we _should_ have exactly one candidate left...
//     println!("{:?}", candidates_1);

//     // but alas...
//     // we don't.
//     // we get a handful of colinear solutions
//     // turns out this approach doesn't quite narrow things down enough :sob:

//     "".to_string()
// }
