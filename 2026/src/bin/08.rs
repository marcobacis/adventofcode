use std::fs;

fn parse(input: &str) -> (Vec<char>, usize, usize) {
    let lines : Vec<_> = input.lines().collect();
    let seed : Vec<char> = lines[0].chars().skip(6).collect();
    let start : usize = lines[1].chars().skip(16).collect::<String>().parse().unwrap();
    let length : usize = lines[2].chars().skip(17).collect::<String>().parse().unwrap();
    (seed, start, length)
}

fn expand(input: &mut Vec<char>, step: usize) {
    let mut append : Vec<char> = input.iter().skip(step-1).take(step).cloned().collect();
    append.reverse();
    input.append(&mut append);
}

fn part_one(input: &str) -> Option<String> {
    let (mut seed, start, length) = parse(input);
    
    let mut step = 1;

    while seed.len() < start + length {
        expand(&mut seed, step);
        step += 1;
    }

    Some(seed[start-1..start+length-1].iter().collect())
}

fn part_two(input: &str) -> Option<u32> {
    None
}


fn main() {
    let input = fs::read_to_string("inputs/08.txt").unwrap();
    advent_of_code::solve(1, &input, part_one);
    advent_of_code::solve(2, &input, part_two);
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn part_one_test() {
        let input = fs::read_to_string("examples/08.txt").unwrap();
        assert_eq!(Some("dceacbed".to_owned()), part_one(&input));
    }

    #[test]
    fn part_two_test() {
        let input = fs::read_to_string("examples/08.txt").unwrap();
        assert_eq!(None, part_two(&input));
    }

}