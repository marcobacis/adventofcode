use std::{collections::{HashSet}, fs};


fn exists(input: &str, n: usize) -> bool {
    let mut classes: Vec<HashSet<char>> = Vec::with_capacity(n);
    classes.resize(n, HashSet::new());

    for (i, c) in input.chars().enumerate() {
        if c != '?' {
            classes[i % n].insert(c);
        }
    }

    classes.iter().all(|c| c.len() <= 1)
}

fn min_period(input: &str) -> usize {
    for n in 1..input.len() {
        if exists(input, n) {
            return n
        }
    }
    input.len()
}

fn part_one(input: &str) -> Option<u32> {
    Some(input.lines().map(|l| min_period(l)).sum::<usize>() as u32)
}

fn part_two(input: &str) -> Option<u32> {
    let input = input.lines().map(|l| l.chars()).flatten().collect::<String>();
    part_one(&input)
}


fn main() {
    let input = fs::read_to_string("inputs/04.txt").unwrap();
    advent_of_code::solve(1, &input, part_one);
    advent_of_code::solve(2, &input, part_two);
}

#[cfg(test)]
mod tests {

    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("rgbrgbrgbr", 3)]
    #[case("?rv", 2)]
    #[case("o??v???y", 5)]
    #[case("??bg?v??", 4)]
    #[case("??b?????", 1)]
    #[case("???", 1)]
    fn part_one_instruction(#[case] input: &str, #[case] output: usize) {
        assert_eq!(output, part_one(input).unwrap() as usize);
    }

    #[test]
    fn part_one_test() {
        let input = fs::read_to_string("examples/04_01.txt").unwrap();
        assert_eq!(Some(16), part_one(&input));
    }

    #[test]
    fn part_two_test() {
        let input = fs::read_to_string("examples/04_02.txt").unwrap();
        assert_eq!(Some(16), part_two(&input));
    }

}