pub type Solver = fn(&str) -> String;

pub mod solutions;
#[allow(clippy::wildcard_imports)]
use crate::solutions::*;

pub static DAYS: &[(&str, &str, Solver)] = &[
    ("day01a", "01.txt", day01a::solve),
    ("day01b", "01.txt", day01b::solve),
    ("day02a", "02.txt", day02a::solve),
    ("day02b", "02.txt", day02b::solve),
    ("day03a", "03.txt", day03a::solve),
    ("day03b", "03.txt", day03b::solve),
    ("day04a", "04.txt", day04a::solve),
    ("day04b", "04.txt", day04b::solve),
    ("day05a", "05.txt", day05a::solve),
    ("day05b", "05.txt", day05b::solve),
    ("day06a", "06.txt", day06a::solve),
    ("day06b", "06.txt", day06b::solve),
    ("day07a", "07.txt", day07a::solve),
    ("day07b", "07.txt", day07b::solve),
];
