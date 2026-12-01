use std::{cmp::Reverse, collections::{BinaryHeap, HashMap}, fs, iter};


fn part_one(input: &str) -> Option<u32> {
    let buckets = occurrences(input);
    Some(top3_product(buckets, |x| x))
}

fn part_two(input: &str) -> Option<u32> {
    let buckets = occurrences(input);
    Some(top3_product(buckets, Reverse))
}

fn occurrences(input: &str) -> HashMap<u32, u32> {
    let mut buckets : HashMap<u32, u32> = HashMap::new();
    let numbers = input.lines().map(|l| l.parse::<u32>().unwrap());
    for n in numbers {
        *buckets.entry(n).or_default() += 1;
    }
    buckets
}

fn top3_product<K: Ord> (buckets: HashMap<u32, u32>, rank: impl Fn(u32) -> K) -> u32 {
    let mut heap = BinaryHeap::from_iter(buckets.iter().map(|(k,v)| (rank(*v),k)));
    iter::from_fn(|| heap.pop()).take(3).map(|(_, k)| k).product()
}


fn main() {
    let input = fs::read_to_string("inputs/01.txt").unwrap();
    advent_of_code::solve(1, &input, part_one);
    advent_of_code::solve(2, &input, part_two);
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn part_one_test() {
        let input = fs::read_to_string("examples/01.txt").unwrap();
        assert_eq!(Some(186276), part_one(&input));
    }

    #[test]
    fn part_two_test() {
        let input = fs::read_to_string("examples/01.txt").unwrap();
        assert_eq!(Some(193050), part_two(&input));
    }
}