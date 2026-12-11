use std::{fs, sync::LazyLock};

use regex::{Regex, regex};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cmp {
    Lt,
    Gt,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Instruction {
    Increment(i64),                 // acc = acc + N
    IncrementIf(i64, Cmp, i64),     // acc = acc + N if acc <|> T
    Decrement(i64),                 // acc = N - acc
    DecrementIf(i64, Cmp, i64),     // acc = N - acc if acc <|> T
}

static RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^acc = (?:acc \+ (-?\d+)|(-?\d+) - acc)(?: if acc (<|>) (-?\d+))?$").unwrap()
});

impl<S: AsRef<str>> From<S> for Instruction {
    fn from(s: S) -> Self {
        let s = s.as_ref().trim();
        let caps = RE
            .captures(s)
            .unwrap();

        let num = |i: usize| -> i64 { caps[i].parse().unwrap() };

        let cond = caps.get(3).map(|op| {
            let cmp = if op.as_str() == "<" { Cmp::Lt } else { Cmp::Gt };
            (cmp, num(4))
        });

        match (caps.get(1).is_some(), cond) {
            (true, None) => Instruction::Increment(num(1)),
            (true, Some((c, t))) => Instruction::IncrementIf(num(1), c, t),
            (false, None) => Instruction::Decrement(num(2)),
            (false, Some((c, t))) => Instruction::DecrementIf(num(2), c, t),
        }
    }
}

impl Instruction {
    pub fn exec(&self, acc: i64) -> i64 {
        match self {
            Instruction::Increment(a) => acc + *a,
            Instruction::IncrementIf(a, Cmp::Lt, b) => if acc < *b { acc + *a } else { acc },
            Instruction::IncrementIf(a, Cmp::Gt, b) => if acc > *b { acc + *a } else { acc },
            Instruction::Decrement(a) => a - acc,
            Instruction::DecrementIf(a, Cmp::Lt, b) => if acc < *b { *a - acc } else { acc },
            Instruction::DecrementIf(a, Cmp::Gt, b) => if acc > *b { *a - acc } else { acc },
        }
    }
}

fn exec(program: &Vec<Instruction>, param: i64) -> i64 {
    let mut acc = param;
    for instruction in program {
        acc = instruction.exec(acc);
    }
    acc
}

fn part_one(input: &str) -> Option<i64> {
    let program : Vec<Instruction> = input.lines().map(|l| l.into()).collect();
    Some(exec(&program, 2026))
}

fn part_two(input: &str) -> Option<i64> {
    None
}


fn main() {
    let input = fs::read_to_string("inputs/11.txt").unwrap();
    advent_of_code::solve(1, &input, part_one);
    advent_of_code::solve(2, &input, part_two);
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn part_one_test() {
        let input = fs::read_to_string("examples/11.txt").unwrap();
        assert_eq!(Some(3545), part_one(&input));
    }

    #[test]
    fn part_two_test() {
        let input = fs::read_to_string("examples/11.txt").unwrap();
        assert_eq!(None, part_two(&input));
    }

}