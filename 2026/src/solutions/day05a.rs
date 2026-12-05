use anyhow::anyhow;
use itertools::Itertools;
use regex::regex;

// operations:
// [A]    => append digit A
// [*A]   => multiply by A
// [/A]   => divide by A
// [A->B] => substitute all digits A for B
// [oct]  => replace with digits of octal represenation
// [bksp] => remove rightmost digit

#[derive(Debug)]
pub enum Op {
    // all numbers are single digits only here
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Substitute(usize, usize),
    Octal,
    Backspace,
}

impl Op {
    pub fn apply(&self, value: usize) -> usize {
        match self {
            Op::Append(d) => value * 10 + d,
            Op::Multiply(d) => value * d,
            Op::Divide(d) => value / d,
            Op::Substitute(a, b) => value
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .unwrap(),
            Op::Octal => format!("{value:o}").parse().unwrap(),
            Op::Backspace => value / 10,
        }
    }

    // for part two. same operations except if the result would be more than 4 digits instead it noops
    pub fn apply_bounded(&self, value: usize) -> usize {
        let new = self.apply(value);
        if new > 9999 { value } else { new }
    }
}

impl std::str::FromStr for Op {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // regex with insignificant whitespace for ease of reading
        // the temptation to write a proper parser is strong, but we'll stick to this
        // it's a little janky, but iy could be worse
        let captures = regex!(
            r"(?x)
          (?<substitute> (?<substitute_digit_a> \d) -> (?<substitute_digit_b> \d))
        | (?<multiply> \* (?<multiply_digit> \d) )
        | (?<divide> / (?<divide_digit> \d) )
        | (?<octal> oct )
        | (?<backspace> bksp ) 
        | (?<append> (?<append_digit> \d) )
    "
        )
        .captures(s)
        .ok_or(anyhow!("invalid operation"))?;

        // lil helper to parse out arguments to the operations
        let get_digit = |name: &str| -> anyhow::Result<usize> {
            captures
                .name(name)
                .ok_or(anyhow!("invalid append"))?
                .as_str()
                .parse()
                .map_err(|e| anyhow!("invalid digit: {e}"))
        };

        if captures.name("append").is_some() {
            return Ok(Op::Append(get_digit("append_digit")?));
        }
        if captures.name("multiply").is_some() {
            return Ok(Op::Multiply(get_digit("multiply_digit")?));
        }
        if captures.name("divide").is_some() {
            return Ok(Op::Divide(get_digit("divide_digit")?));
        }
        if captures.name("substitute").is_some() {
            return Ok(Op::Substitute(
                get_digit("substitute_digit_a")?,
                get_digit("substitute_digit_b")?,
            ));
        }
        if captures.name("octal").is_some() {
            return Ok(Op::Octal);
        }
        if captures.name("backspace").is_some() {
            return Ok(Op::Backspace);
        }

        Err(anyhow!("invalid command"))
    }
}

pub fn solve(input: &str) -> String {
    let ops = input
        .split_whitespace()
        .map(str::parse::<Op>)
        .collect::<Result<Vec<Op>, anyhow::Error>>()
        .unwrap();

    let we_need_to_go_deeper = |value: usize| ops.iter().map(move |op| op.apply(value));

    let results = [0]
        .into_iter()
        .flat_map(we_need_to_go_deeper)
        .unique()
        .flat_map(we_need_to_go_deeper)
        .unique()
        .flat_map(we_need_to_go_deeper)
        .unique();

    results.sum::<usize>().to_string()
}
