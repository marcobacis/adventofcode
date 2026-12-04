use std::{collections::VecDeque, fs};

fn matches(goal: &Vec<char>, input: &Vec<char>) -> bool {
    if goal.len() != input.len() {
        return false;
    }

    for i in 0..input.len() {
        if goal[i] == '?' {
            continue;
        }
        if goal[i] != input[i] {
            return false;
        }
    }

    return true;
}

fn find_instructions(input: &str) -> String {
    let input: Vec<char>  = input.chars().collect();
    let letters = vec!['r','o','y','g','b','v'];

    // BFS search

    let mut queue:  VecDeque<Vec<char>> = if input[0] == '?' { letters.iter().map(|l| vec![*l]).collect() } else { VecDeque::from(vec![vec![input[0]]]) };

    while !queue.is_empty() {

        let curr = queue.pop_back().unwrap();

        if curr.len() > input.len() {
            continue;
        }

        let attempt = curr.iter().cycle().take(input.len()).cloned().collect();

        let result = matches(&input, &attempt);
        if result {
            return curr.into_iter().collect();
        }

        let tries = if input[curr.len()] == '?' { &letters } else { &vec![input[curr.len()]]};
        for letter in tries {
            let mut new = curr.clone();
            new.push(*letter);
            queue.push_front(new);
        }
    }

    input.iter().collect()
}

fn part_one(input: &str) -> Option<u32> {
    Some(input.lines().map(|l| find_instructions(l).len()).sum::<usize>() as u32)
}

fn part_two(input: &str) -> Option<u32> {
    None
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
        assert_eq!(output, find_instructions(&input).len());
    }

    #[test]
    fn part_one_test() {
        let input = fs::read_to_string("examples/04.txt").unwrap();
        assert_eq!(Some(16), part_one(&input));
    }

    #[test]
    fn part_two_test() {
        let input = fs::read_to_string("examples/04.txt").unwrap();
        assert_eq!(None, part_two(&input));
    }

}