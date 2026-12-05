use std::{collections::{HashSet, VecDeque}, fs};

use regex::Regex;

#[derive(Debug, Eq, PartialEq, Hash)]
enum Button {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Octal,
    Backspace,
}

fn parse_single(input: &str) -> Option<Button> {
    let re = Regex::new(
        r"^\[(?:(?P<from>\d+)->(?P<to>\d+)|(?P<op>[*/])(?P<opn>\d+)|(?P<n>\d+)|(?P<oct>oct)|(?P<bksp>bksp))\]$",
    )
    .unwrap();

    let c = re.captures(input)?;

    if let (Some(a), Some(b)) = (c.name("from"), c.name("to")) {
        return Some(Button::Replace(
            a.as_str().parse().ok()?,
            b.as_str().parse().ok()?,
        ));
    }
    if let (Some(op), Some(n)) = (c.name("op"), c.name("opn")) {
        let n = n.as_str().parse().ok()?;
        return Some(if op.as_str() == "*" {
            Button::Multiply(n)
        } else {
            Button::Divide(n)
        });
    }
    if let Some(n) = c.name("n") {
        return Some(Button::Append(n.as_str().parse().ok()?));
    }
    if c.name("oct").is_some() {
        return Some(Button::Octal);
    }
    if c.name("bksp").is_some() {
        return Some(Button::Backspace);
    }
    None
}

fn parse(input: &str) -> Vec<Button> {
    input.split(" ").map(|s| parse_single(s).unwrap()).collect()
}

fn compute(n: u32, button: &Button) -> u32 {
    match button {
        Button::Multiply(o) => n * o,
        Button::Divide(o) => n / o,
        Button::Octal => format!("{n:o}").parse().unwrap(),
        Button::Append(o) => {
            if n == 0 {
                *o
            } else {
                n * 10 + o
            }
        }
        Button::Backspace => n / 10,
        Button::Replace(a, b) => n
            .to_string()
            .replace(&a.to_string(), &b.to_string())
            .parse()
            .unwrap(),
    }
}

fn part_one(input: &str) -> Option<u32> {
    let buttons = parse(input);

    let mut reachable = HashSet::new();
    for b1 in &buttons {
        for b2 in &buttons {
            for b3 in &buttons {
                let reached = compute(compute(compute(0, b1), b2), b3);
                reachable.insert(reached);
            }
        }
    }
    Some(reachable.iter().sum())
}

fn part_two(input: &str) -> Option<u32> {
    let buttons = parse(input);

    let mut reachable: HashSet<u32> = HashSet::new();
    
    let mut queue = VecDeque::from(vec![0]);

    while !queue.is_empty() {
        let curr = queue.pop_back().unwrap();

        for b in &buttons {
            let new_value = compute(curr, b);
            if new_value < 10000 && !reachable.contains(&new_value){
                queue.push_front(new_value);
                reachable.insert(new_value);
            }
        }
    }

    Some(reachable.iter().sum())
}

fn main() {
    let input = fs::read_to_string("inputs/05.txt").unwrap();
    advent_of_code::solve(1, &input, part_one);
    advent_of_code::solve(2, &input, part_two);
}

#[cfg(test)]
mod tests {

    use super::*;
    use rstest::rstest;

    #[rstest]
    // #[case("[8]", Button::Append(8))]
    #[case("[*3]", Button::Multiply(3))]
    // #[case("[/4]", Button::Divide(4))]
    // #[case("[0->8]", Button::Replace(0,8))]
    #[case("[oct]", Button::Octal)]
    #[case("[bksp]", Button::Backspace)]
    fn test_parse(#[case] input: &str, #[case] output: Button) {
        assert_eq!(output, parse_single(input).unwrap());
    }

    #[test]
    fn part_one_test() {
        let input = fs::read_to_string("examples/05.txt").unwrap();
        assert_eq!(Some(4268), part_one(&input));
    }

    #[test]
    fn part_two_test() {
        let input = fs::read_to_string("examples/05.txt").unwrap();
        assert_eq!(Some(35332647), part_two(&input));
    }
}
