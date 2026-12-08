use std::fs;

fn parse(input: &str) -> (Vec<char>, usize, usize) {
    let lines : Vec<_> = input.lines().collect();
    let seed : Vec<char> = lines[0].chars().skip(6).collect();
    let start : usize = lines[1].chars().skip(16).collect::<String>().parse().unwrap();
    let length : usize = lines[2].chars().skip(17).collect::<String>().parse().unwrap();
    (seed, start, length)
}

fn get_char(seed: &Vec<char>, pos: usize) -> char {
     /*
    0 1 2 3 4 5 6 7 8 9 10 11 12 13
    
    Round 1: 0
    Round 2: 2 1 
    Round 3: 4 3 2
    Round 4: 6 5 4 3
    Round 5: 8 7 6 5 4
    Round 6: 10 9 8 7 6 5
    Round 7: 12 11 10 9 8 7 6

    Each round grows like a triangular number
    We find the character recursively, finding the position in the last round,
    where this char comes from (previous round), and recursing in that round
    */

    let n = seed.len();
    let mut idx = pos - 1;

    while idx >= n {
        // Remove seed len, remain with triangular number - based offset
        let offset = (idx - n) as u64;

        // From triangular number formula t = t * (t+1) / 2
        let round = ((1.0 + (1.0 + 8.0 * offset as f64).sqrt()) / 2.0).floor() as u64;

        // Previous round (round-1) still triangular, so same formula for start
        let index_in_round = offset - (round - 1) * round / 2;
        
        idx = ((2 * round - 2) - index_in_round) as usize;
    }

    seed[idx]
}

fn part_one(input: &str) -> Option<String> {
    let (seed, start, length) = parse(input);
    let result = (start..start+length).map(|pos| get_char(&seed, pos)).collect();
    Some(result)
}

fn part_two(input: &str) -> Option<String> {
    let (seed, start, length) = parse(input);
    let start = start + 100000000000000;
    let result = (start..start+length).map(|pos| get_char(&seed, pos)).collect();
    Some(result)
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
        assert_eq!(Some("edebcaac".to_owned()), part_two(&input));
    }

}