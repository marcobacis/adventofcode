use std::{
    collections::{BinaryHeap, HashSet, VecDeque},
    fs,
};

use advent_of_code::{
    coordinate::{Coordinate, EAST, NORTH, SOUTH, WEST},
    grid::Grid,
};

fn fill_distance(grid: &Grid<char>, distance_matrix: &mut Grid<usize>, from: &Coordinate) {
    let mut visited = HashSet::new();
    let mut queue = VecDeque::from(vec![(*from, 0)]);

    while let Some((curr, distance)) = queue.pop_front() {
        distance_matrix.set(&curr, distance);
        visited.insert(curr);

        for c in curr.around() {
            if let Some(&value) = grid.get(&c)
                && value != '#'
                && !visited.contains(&c)
            {
                queue.push_back((c, distance + 1));
            }
        }
    }
}

fn part_one_solve(grid: &Grid<char>) -> u64 {
    let robots = grid.find_all('@');
    let shelters = grid.find_all('S');

    let mut distance = Grid::initialize(grid.height, grid.width, usize::MAX);
    for s in shelters {
        fill_distance(grid, &mut distance, &s);
    }

    robots.iter().map(|r| distance.get(r).unwrap()).sum::<usize>() as u64
}

#[derive(Eq, PartialEq)]
struct State {
    h: usize,
    robots: Vec<Coordinate>,
    cost: u64,
}

impl State {
    fn next_states(&self, grid: &Grid<char>, distances: &Grid<usize>) -> Vec<State> {
        let mut states = vec![];
        for dir in [NORTH, SOUTH, EAST, WEST] {
            let next: Vec<_> = self
                .robots
                .iter()
                .map(|c| {
                    let n = *c + dir;
                    match grid.get(&n) {
                        Some(v) if *v != '#' => n,
                        _ => *c,
                    }
                })
                .collect();

            let g = *next.iter()
                .map(|c| distances.get(&c).unwrap())
                .max().unwrap();

            states.push(State {
                h: self.cost as usize + g,
                robots: next,
                cost: self.cost + 1,
            });
        }
        states
    }
}

impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        other.h.partial_cmp(&self.h)
    }
}

impl Ord for State {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other.h.cmp(&self.h)
    }
}

fn part_two_solve(grid: &Grid<char>) -> u64 {
    let robots = grid.find_all('@');

    let mut distances = Grid::initialize(grid.height, grid.width, usize::MAX);
    for s in grid.find_all('S') {
        fill_distance(grid, &mut distances, &s);
    }
    
    let mut visited = HashSet::new();
    let mut open = BinaryHeap::new();
    open.push(State {
        h: 0,
        robots: robots.clone(),
        cost: 0,
    });

    while let Some(curr) = open.pop() {
        if curr.robots.iter().all(|r| *distances.get(r).unwrap() == 0) {
            return curr.cost;
        }
        if visited.contains(&curr.robots) {
            continue;
        }
        visited.insert(curr.robots.clone());

        for s in curr.next_states(grid, &distances) {
            open.push(s);
        }
    }
    u64::MAX
}

fn part_one(input: &str) -> Option<u64> {
    Some(
        input
            .split("\n\n")
            .map(|g| part_one_solve(&Grid::new_chars(g)))
            .product(),
    )
}

fn part_two(input: &str) -> Option<u64> {
    Some(
        input
            .split("\n\n")
            .map(|g| part_two_solve(&Grid::new_chars(g)))
            .product(),
    )
}

fn main() {
    let input = fs::read_to_string("inputs/10.txt").unwrap();
    advent_of_code::solve(1, &input, part_one);
    advent_of_code::solve(2, &input, part_two);
}

#[cfg(test)]
mod tests {

    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case(0, 28)]
    #[case(1, 36)]
    #[case(2, 48)]
    fn part_one_solve_test(#[case] idx: usize, #[case] goal: u64) {
        let input = fs::read_to_string("examples/10.txt").unwrap();
        let grids: Vec<_> = input.split("\n\n").map(|s| Grid::new_chars(s)).collect();
        assert_eq!(goal, part_one_solve(&grids[idx]));
    }

    #[rstest]
    #[case(0, 21)]
    #[case(1, 16)]
    #[case(2, 34)]
    fn part_two_solve_test(#[case] idx: usize, #[case] goal: u64) {
        let input = fs::read_to_string("examples/10.txt").unwrap();
        let grids: Vec<_> = input.split("\n\n").map(|s| Grid::new_chars(s)).collect();
        assert_eq!(goal, part_two_solve(&grids[idx]));
    }

    #[test]
    fn part_one_test() {
        let input = fs::read_to_string("examples/10.txt").unwrap();
        assert_eq!(Some(48384), part_one(&input));
    }

    #[test]
    fn part_two_test() {
        let input = fs::read_to_string("examples/10.txt").unwrap();
        assert_eq!(Some(11424), part_two(&input));
    }
}
