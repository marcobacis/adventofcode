use std::{collections::HashMap, fs};

use regex::{regex};

#[derive(Debug, Clone)]
enum Instruction {
    Position(i32,i32),
    Vector(i32, i32, String),
    Middle(String, String)
}

impl Instruction {
    fn is_position(&self) -> bool {
        match self {
            Instruction::Position(_, _) => true,
            _ => false,
        }
    }

    fn as_position(&self) -> Option<(i32,i32)> {
        match *self {
            Self::Position(y, x) => Some((y,x)),
            _ => None
        }
    }
}

fn parse_row(value: &str) -> Option<(String, Instruction)> {
    let isa_re = regex!(r"([A-Z]+) is at ([\+-]?\d+),([\+-]?\d+)");
    if let Some(cap)  = isa_re.captures(value) {
        return Some((
            cap[1].to_string(), 
            Instruction::Position(cap[2].parse().unwrap(), cap[3].parse().unwrap())
        ));
    }
    let from_re = regex!(r"([A-Z]+) is ([\+-]?\d+),([\+-]?\d+) from ([A-Z]+)");
    if let Some(cap) = from_re.captures(value) {
        return Some((
            cap[1].to_string(), 
            Instruction::Vector(cap[2].parse().unwrap(), cap[3].parse().unwrap(), cap[4].to_string())
        ));
    }
    let between_re = regex!(r"([A-Z]+) is between ([A-Z]+) and ([A-Z]+)");
    if let Some(cap) = between_re.captures(value) {
        return Some((
            cap[1].to_string(), 
            Instruction::Middle(cap[2].to_string(), cap[3].to_string())
        ));
    }
    None
}

fn parse(input: &str) -> HashMap<String, Instruction> {
    let mut result = HashMap::new();
    let rows = input.lines().filter_map(|l| parse_row(l));
    for (value, instruction) in rows {
        result.insert(value, instruction);
    }
    result
}

fn compute_position(map: &mut HashMap<String, Instruction>, target: &str) -> Option<(i32,i32)> {
    let mut stack : Vec<String> = vec![target.to_owned()];

    while let Some(idx) = stack.last() {
        let resolved = match &map[idx] {
            Instruction::Vector(dy, dx, from) => {
                match map[from].as_position() {
                    Some((y,x)) => Instruction::Position(y+dy,x+dx),
                    None => {
                        stack.push(from.clone());
                        continue;
                    },
                }
            },
            Instruction::Middle(a, b) => {
                match (map[a].as_position(), map[b].as_position()) {
                    (Some((ya, xa)), Some((yb, xb))) => Instruction::Position((ya+yb)/2, (xa+xb)/2),
                    (va,vb) => {
                        if va.is_none() {
                            stack.push(a.clone());
                        }
                        if vb.is_none() {
                            stack.push(b.clone());
                        }
                        continue;
                    },
                }
            },
            position => position.clone(),
        };

        if resolved.is_position() {
            let name = stack.pop().unwrap();
            map.insert(name, resolved);
        }
    }


    map.get(target).unwrap().as_position()
}

fn part_one(input: &str) -> Option<String> {
    let mut map = parse(input);
    let (y,x) = compute_position(&mut map, "SHOVEL").unwrap();
    Some(format!("{},{}", y,x))
}

fn part_two(input: &str) -> Option<String> {
    None
}


fn main() {
    let input = fs::read_to_string("inputs/07.txt").unwrap();
    advent_of_code::solve(1, &input, part_one);
    advent_of_code::solve(2, &input, part_two);
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn part_one_test() {
        let input = fs::read_to_string("examples/07.txt").unwrap();
        assert_eq!(Some("10185,13797".to_string()), part_one(&input));
    }

    #[test]
    fn part_two_test() {
        let input = fs::read_to_string("examples/07.txt").unwrap();
        assert_eq!(None, part_two(&input));
    }

}