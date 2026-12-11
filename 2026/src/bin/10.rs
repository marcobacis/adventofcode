use std::{
    collections::{BinaryHeap, HashSet, VecDeque},
    fs,
};

use advent_of_code::{
    coordinate::{Coordinate, EAST, NORTH, SOUTH, WEST},
    grid::Grid,
};

fn path(grid: &Grid<char>, start: &Coordinate, end: &Coordinate) -> Option<u64> {
    let mut queue = VecDeque::from(vec![(*start, 0)]);
    let mut visited = HashSet::new();

    while let Some((curr, distance)) = queue.pop_front() {
        visited.insert(curr);
        if curr == *end {
            return Some(distance);
        }

        for c in curr.around() {
            if let Some(&value) = grid.get(&c)
                && value != '#'
                && !visited.contains(&c)
            {
                queue.push_back((c, distance + 1));
            }
        }
    }

    None
}

fn part_one_solve(grid: &Grid<char>) -> u64 {
    let robots = grid.find_all('@');
    let shelters = grid.find_all('S');

    let mut distances = Vec::new();
    for r in &robots {
        for s in &shelters {
            if let Some(d) = path(&grid, r, s) {
                distances.push(d);
            }
        }
    }
    distances.iter().sum::<u64>()
}

fn find_goals(
    grid: &Grid<char>,
    robots: &Vec<Coordinate>,
    shelters: &Vec<Coordinate>,
) -> Vec<Coordinate> {
    let mut goal = vec![];
    for r in robots {
        let reachable: Vec<_> = shelters
            .iter()
            .filter_map(|s| {
                if let Some(_) = path(&grid, r, s) {
                    Some(s)
                } else {
                    None
                }
            })
            .collect();

        if reachable.len() != 1 {
            panic!("Malformed puzzle");
        } else {
            goal.push(*reachable[0]);
        }
    }
    goal
}

fn distance_matrix(grid: &Grid<char>, from: &Coordinate) -> Grid<usize> {
    let mut result = Grid::initialize(grid.height, grid.width, usize::MAX);

    let mut visited = HashSet::new();
    let mut queue = VecDeque::from(vec![(*from, 0)]);

    while let Some((curr, distance)) = queue.pop_front() {
        result.set(&curr, distance);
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
    result
}

#[derive(Eq, PartialEq)]
struct State {
    h: usize,
    robots: Vec<Coordinate>,
    cost: u64,
}

impl State {
    fn next_states(&self, grid: &Grid<char>, distances: &Vec<Grid<usize>>) -> Vec<State> {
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

            let g = *next.iter().enumerate()
                .map(|(i, c)| distances[i].get(&c).unwrap())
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
    // Reorder shelters based on reachability by robot
    let shelters = grid.find_all('S');
    let shelters = find_goals(grid, &robots, &shelters);
    let distances: Vec<_> = shelters.iter().map(|s| distance_matrix(grid, s)).collect();

    let mut visited = HashSet::new();
    let mut open = BinaryHeap::new();
    open.push(State {
        h: 0,
        robots: robots.clone(),
        cost: 0,
    });

    while let Some(curr) = open.pop() {
        if curr.robots == shelters {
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
