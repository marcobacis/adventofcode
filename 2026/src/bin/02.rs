use std::fs;

use itertools::Itertools;

fn part_one(input: &str) -> Option<u32> {
    Some(run_program(input))
}

fn part_two(input: &str) -> Option<u32> {
    let program : String = input.chars()
        .sorted_by(|a,b| Ord::cmp(&distance('r', *b), &distance('r',*a)))
        .collect();
    Some(run_program(&program))
}

fn run_program(program: &str) -> u32 {
    let mut curr = 'r';
    let mut total = 0;

    for c in program.chars() {
        total += distance(curr, c);
        curr = c;
    }

    total
}

fn distance(from: char, to: char) -> u32 {
    ((index(to) - index(from) - 1).rem_euclid(6) + 1) as u32
}

const fn index(c: char) -> i32 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("invalid color"),
    }
}

fn main() {
    let input = fs::read_to_string("inputs/02.txt").unwrap();
    advent_of_code::solve(1, &input, part_one);
    advent_of_code::solve(2, &input, part_two);
}

#[cfg(test)]
mod tests {

    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("obbvb", 16)]
    #[case("roygbv", 11)]
    #[case("vbgyor", 30)]
    #[case("vvvvvv", 35)]
    fn part_one_test(#[case] input: &str, #[case]output: u32) {
        assert_eq!(Some(output), part_one(input));
    }

    #[rstest]
    #[case("rybryb", 32)]
    #[case("vrvbvg", 33)]
    #[case("groovyyoyo", 55)]
    #[case("roygbvroygbvroygbv", 103)]
    fn part_two_test(#[case] input: &str, #[case]output: u32) {
        assert_eq!(Some(output), part_two(&input));
    }
}