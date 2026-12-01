pub type Solver = fn(&str) -> String;

pub mod solutions;
use crate::solutions::*;

pub static DAYS: &[(&str, &str, Solver)] = &[
    ("day01a", "01.txt", day01a::solve),
    ("day01b", "01.txt", day01b::solve),
];
