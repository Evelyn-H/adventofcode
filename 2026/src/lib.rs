pub type Solver = fn(&str) -> String;

pub mod solutions;
use crate::solutions::*;

pub static DAYS: &[(&str, Solver)] = &[("day01", day01::solve), ("day02", day02::solve)];
