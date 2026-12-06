use std::{
    cmp::Ordering,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
};

use itertools::Itertools;

#[derive(Debug, Clone, Eq, PartialEq)]
struct Open {
    x: usize,
    y: usize,
    placed_neighbors: HashSet<usize>,
}

// impl `Ord` so we can have our priority queue sort shortest-first
impl Ord for Open {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .placed_neighbors
            .len()
            .cmp(&self.placed_neighbors.len())
            // and then as a deterministic tie-breaker
            .then_with(|| self.x.cmp(&other.x))
            .then_with(|| self.y.cmp(&other.y))
    }
}

// also gotta impl this cause rust says so
impl PartialOrd for Open {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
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
    let mut grid: Vec<Vec<usize>> = (0..size).map(|_| Vec::with_capacity(size)).collect_vec();
    // find the 4 corners
    let corners = map.iter().filter(|n| n.1.len() == 2).collect_vec();
    // then arbitrarily pick one to start with
    let start = *corners[0].0;
    grid[0][0] = start;
    // and also arbitrarily place its neighbors.
    // once this is done there's no more ambiguity left
    let mut start_neighbors = map[&start].iter();
    grid[0][1] = *start_neighbors.next().unwrap();
    grid[1][0] = *start_neighbors.next().unwrap();
    // remove the placed nodes from the map
    map.remove(&start);
    // and remove start node from the neighbor lists of its neighbors
    map.get_mut(&grid[0][1]).unwrap().remove(&start);
    map.get_mut(&grid[1][0]).unwrap().remove(&start);

    // keep track of open spots next to nodes we've placed
    // initialised with the three spots next to the three starting nodes we placed
    let mut open: BinaryHeap<Open> = BinaryHeap::new();
    open.push(Open {
        x: 2,
        y: 0,
        placed_neighbors: [grid[0][1]].into_iter().collect(),
    });
    open.push(Open {
        x: 0,
        y: 1,
        placed_neighbors: [grid[0][1], grid[1][0]].into_iter().collect(),
    });
    open.push(Open {
        x: 0,
        y: 2,
        placed_neighbors: [grid[1][0]].into_iter().collect(),
    });

    // now there's no more ambiguity left and we're off to the races
    while let Some(next) = open.pop() {
        // find the intersection of remaining neighbors of the neigbors
        if next.placed_neighbors.len() < 2 {
            todo!();
            continue;
        }
        // if we did everything right we should only ever need two here
        let mut placed = next.placed_neighbors.iter();
        let a = *placed.next().unwrap();
        let b = *placed.next().unwrap();
        let mut intersection = map.get(&a).unwrap().intersection(map.get(&b).unwrap());
        // in theory there should only be one. we're being real sloppy here
        let to_place = *intersection.next().unwrap();
        // and place it
        grid[next.x][next.y] = to_place;
        // push new open neighbors
        open.push(Open {
            x: 0,
            y: 1,
            placed_neighbors: [grid[0][1], grid[1][0]].into_iter().collect(),
        });
    }

    "".to_string()
}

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
