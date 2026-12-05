use advent2026::{DAYS, Solver};
use clap::Parser;
use std::{
    fs,
    time::{Duration, Instant},
};
use took::Took;

/// advent of code 2026 solutions runner
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// day to run (if not given all days will be run in sequence)
    #[arg(short, long)]
    day: Option<String>,

    /// run each day multiple times to get a more representative time estimate
    #[arg(short, long, default_value_t = false)]
    benchmark: bool,

    /// number of runs for each day when benchmarking
    #[arg(short, long, default_value_t = 100, requires = "benchmark")]
    runs: usize,
}

struct Stats {
    pub min: Duration,
    pub mean: Duration,
    pub max: Duration,
}

fn measure<F: FnMut()>(runs: usize, mut f: F) -> Stats {
    assert!(runs > 0, "runs must be at least 1");

    let mut min = Duration::MAX;
    let mut max = Duration::ZERO;
    let mut sum = Duration::ZERO;

    for _ in 0..runs {
        let start = Instant::now();
        f();
        let took = start.elapsed();
        min = min.min(took);
        max = max.max(took);
        sum += took;
    }

    Stats {
        min,
        max,
        mean: sum / u32::try_from(runs).unwrap(),
    }
}

fn main() {
    let args = Args::parse();

    let run_day = |name: &str, file: &str, solver: Solver| {
        println!("== {name} == ");
        // read input outside of measurements
        let input = fs::read_to_string(format!("inputs/{file}")).expect("missing input file");
        let solution = solver(&input); // doubles as warmup if benchmarking
        if args.benchmark {
            println!("(benchmarking, {} runs)", args.runs);
            let stats = measure(args.runs, || {
                solver(&input);
            });
            println!("min: {}", Took::from_std(stats.min));
            println!("mean: {}", Took::from_std(stats.mean));
            println!("max: {}", Took::from_std(stats.max));
            println!();
        }
        println!("solution: {solution}");
        println!();
    };

    if let Some(day) = args.day {
        if let Some(&(name, file, solver)) = DAYS
            .iter()
            .find(|(name, _, _)| name == &day || name == &format!("day{day}"))
        {
            run_day(name, file, solver);
        } else {
            eprintln!("day not found!");
        }
    } else {
        for &(name, file, solver) in DAYS {
            run_day(name, file, solver);
        }
    }
}
