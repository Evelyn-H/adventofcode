use anyhow::anyhow;
use regex::regex;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Instruction {
    At {
        name: String,
        x: isize,
        y: isize,
    },
    From {
        name: String,
        origin: String,
        x: isize,
        y: isize,
    },
    Between {
        name: String,
        a: String,
        b: String,
    },
    // this one is only needed as an artificial instruction in 07b
    Toss {
        name: String,
        origin: String,
        beyond: String,
    },
}

impl Instruction {
    pub fn name(&self) -> &str {
        match self {
            Instruction::At { name, .. }
            | Instruction::From { name, .. }
            | Instruction::Toss { name, .. }
            | Instruction::Between { name, .. } => name,
        }
    }
}

impl std::str::FromStr for Instruction {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // regex with insignificant whitespace for ease of reading
        // the temptation to write a proper parser is strong, but we'll stick to this
        // it's a little janky, but iy could be worse

        // e.g. A is at 10606,13707
        let at_regex = regex!(r"([[:alpha:]]*) is at ([-+]?\d*),([-+]?\d*)");
        // e.g. C is -91,+60 from D
        let from_regex = regex!(r"([[:alpha:]]*) is ([-+]?\d*),([-+]?\d*) from ([[:alpha:]]*)");
        // e.g. SHOVEL is between F and C
        let between_regex = regex!(r"([[:alpha:]]*) is between ([[:alpha:]]*) and ([[:alpha:]]*)");

        if let Some(captures) = at_regex.captures(s) {
            return Ok(Instruction::At {
                name: captures[1].to_owned(),
                x: captures[2].parse().unwrap(),
                y: captures[3].parse().unwrap(),
            });
        }

        if let Some(captures) = from_regex.captures(s) {
            return Ok(Instruction::From {
                name: captures[1].to_owned(),
                x: captures[2].parse().unwrap(),
                y: captures[3].parse().unwrap(),
                origin: captures[4].to_owned(),
            });
        }

        if let Some(captures) = between_regex.captures(s) {
            return Ok(Instruction::Between {
                name: captures[1].to_owned(),
                a: captures[2].to_owned(),
                b: captures[3].to_owned(),
            });
        }

        Err(anyhow!("invalid command"))
    }
}

fn find(target: &str, instructions: &[Instruction]) -> (isize, isize) {
    // find the instruction that tells us where our target is
    // println!("looking for {target} with {instruction:?}");
    let instruction = instructions.iter().find(|i| i.name() == target).unwrap();

    let found = match instruction {
        Instruction::At { name: _, x, y } => (*x, *y),
        Instruction::From {
            name: _,
            origin,
            x,
            y,
        } => {
            let origin_location = find(origin, instructions);
            (origin_location.0 + x, origin_location.1 + y)
        }
        Instruction::Between { name: _, a, b } => {
            let a_location = find(a, instructions);
            let b_location = find(b, instructions);
            (
                isize::midpoint(a_location.0, b_location.0),
                isize::midpoint(a_location.1, b_location.1),
            )
        }
        Instruction::Toss { .. } => unimplemented!("not used for 07a"),
    };
    // println!("found {target} at {found:?}");
    found
}

pub fn solve(input: &str) -> String {
    let instructions = input
        .lines()
        .map(str::parse::<Instruction>)
        .collect::<Result<Vec<Instruction>, anyhow::Error>>()
        .unwrap();
    // println!("instructions: {instructions:?}");

    let target = "SHOVEL";
    let shovel_location = find(target, &instructions);
    // println!("found SHOVEL at {shovel_location:?}");

    format!("{},{}", shovel_location.0, shovel_location.1)
}
