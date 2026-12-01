pub type Solver = fn(&str) -> String;

pub mod solutions;
use crate::solutions::*;

pub static DAYS: &[(&str, Solver)] = &[("day01a", day01a::solve), ("day01b", day01b::solve)];
