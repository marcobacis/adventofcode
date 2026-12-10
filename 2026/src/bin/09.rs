use std::{collections::HashSet, fs};

use advent_of_code::{
    coordinate::{Coordinate, EAST, NORTH, SOUTH, WEST},
    grid::Grid,
};

fn part_one(input: &str) -> Option<u64> {
    let mut grid = Board::new(input);

    grid.deduce_loop();

    Some(grid.cost())
}

fn part_two(input: &str) -> Option<u64> {
    let mut grid = Board::new(input);
    grid.deduce_loop();

    let total = grid.total_cells();

    let mut stack = vec![grid];

    while !stack.is_empty() {
        let curr = stack.pop().unwrap();

        if curr.is_single_loop() {
            return Some(curr.cost());
        }

        if let Some(void) = curr.candidate() {
            let candidates = curr.deduce(&void);
            for candidate in candidates {
                let mut next = curr.clone();
                next.set(&void, candidate);
                if next.deduce_loop() && !next.has_small_cycle(total) {
                    stack.push(next);
                }
            }
        };
    }

    None
}

fn base_print_cost(c: &char) -> u64 {
    match c {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        _ => 0,
    }
}

fn openings(ch: char) -> Option<[Coordinate; 2]> {
    Some(match ch {
        '|' => [NORTH, SOUTH],
        '-' => [EAST, WEST],
        'F' => [EAST, SOUTH],
        '7' => [SOUTH, WEST],
        'L' => [NORTH, EAST],
        'J' => [NORTH, WEST],
        _ => return None,
    })
}

#[derive(Clone)]
struct Board {
    grid: Grid<char>,
}

impl Board {
    fn new(input: &str) -> Self {
        Self {
            grid: Grid::new_chars(input),
        }
    }

    pub fn set(&mut self, coordinate: &Coordinate, value: char) {
        self.grid.set(coordinate, value)
    }

    fn cost(&self) -> u64 {
        let mut cost = 0;
        for y in 0..self.grid.height {
            for x in 0..self.grid.width {
                let base =
                    base_print_cost(self.grid.get(&Coordinate::new(y as i32, x as i32)).unwrap());
                let factor = 1 + (y + x * 1000) as u64;
                cost += base * factor;
            }
        }
        cost
    }

    fn total_cells(&self) -> usize {
        self.grid.values().filter(|c| **c != '#').count()
    }

    fn next(&self, c: &Coordinate, from: &Coordinate) -> Option<Coordinate> {
        let value = self.grid.get(c).unwrap();
        let diff = *from - *c;

        let next = match (value, diff) {
            ('|', NORTH) => Some(*c + SOUTH),
            ('|', SOUTH) => Some(*c + NORTH),
            ('-', EAST) => Some(*c + WEST),
            ('-', WEST) => Some(*c + EAST),
            ('F', EAST) => Some(*c + SOUTH),
            ('F', SOUTH) => Some(*c + EAST),
            ('7', SOUTH) => Some(*c + WEST),
            ('7', WEST) => Some(*c + SOUTH),
            ('L', NORTH) => Some(*c + EAST),
            ('L', EAST) => Some(*c + NORTH),
            ('J', NORTH) => Some(*c + WEST),
            ('J', WEST) => Some(*c + NORTH),
            _ => None,
        };

        match next {
            Some(c) => {
                if self.grid.is_inside(&c) {
                    Some(c)
                } else {
                    None
                }
            }
            None => None,
        }
    }

    fn deduce_loop(&mut self) -> bool {
        loop {
            let mut deduced = 0;

            for y in 0..self.grid.height {
                for x in 0..self.grid.width {
                    let c = Coordinate::new(y as i32, x as i32);

                    let d = self.deduce(&c);
                    if d.len() == 1 {
                        self.grid.set(&c, d[0]);
                        deduced += 1;
                    }

                    if *self.grid.get(&c).unwrap() == '.' && d.is_empty() {
                        return false;
                    }
                }
            }

            if deduced == 0 {
                return true;
            }
        }
    }

    fn deduce(&self, c: &Coordinate) -> Vec<char> {
        let value = self.grid.get(&c).unwrap();
        if *value != '.' {
            return vec![];
        }

        let blocked = [
            self.is_blocked(&c, &NORTH),
            self.is_blocked(&c, &EAST),
            self.is_blocked(&c, &SOUTH),
            self.is_blocked(&c, &WEST),
        ];

        let deduced_by_blocks = match blocked {
            [false, true, false, true] => vec!['|'],
            [true, false, true, false] => vec!['-'],
            [true, false, false, true] => vec!['F'],
            [true, true, false, false] => vec!['7'],
            [false, false, true, true] => vec!['L'],
            [false, true, true, false] => vec!['J'],
            [true, false, false, false] => vec!['-', 'F', '7'],
            [false, true, false, false] => vec!['|', '7', 'J'],
            [false, false, true, false] => vec!['-', 'L', 'J'],
            [false, false, false, true] => vec!['|', 'L', 'F'],
            [false, false, false, false] => vec!['|', '-', 'F', '7', 'L', 'J'],
            _ => vec![],
        };

        let forced = [
            self.is_forced(&c, &NORTH),
            self.is_forced(&c, &EAST),
            self.is_forced(&c, &SOUTH),
            self.is_forced(&c, &WEST),
        ];

        let deduced_by_forces = match forced {
            [true, false, true, false] => vec!['|'],
            [false, true, false, true] => vec!['-'],
            [false, true, true, false] => vec!['F'],
            [false, false, true, true] => vec!['7'],
            [true, true, false, false] => vec!['L'],
            [true, false, false, true] => vec!['J'],
            [true, false, false, false] => vec!['|', 'J', 'L'],
            [false, true, false, false] => vec!['-', 'F', 'L'],
            [false, false, true, false] => vec!['|', 'F', '7'],
            [false, false, false, true] => vec!['-', '7', 'J'],
            [false, false, false, false] => vec!['|', '-', 'F', '7', 'L', 'J'],
            _ => vec![],
        };

        let deduced_by_blocks: HashSet<char> =
            HashSet::from_iter(deduced_by_blocks.iter().cloned());
        let deduced_by_forces: HashSet<char> =
            HashSet::from_iter(deduced_by_forces.iter().cloned());
        deduced_by_blocks
            .intersection(&deduced_by_forces)
            .cloned()
            .collect()
    }

    fn is_blocked(&self, c: &Coordinate, dir: &Coordinate) -> bool {
        let goal = *c + *dir;

        let blocking = match dir {
            &NORTH => vec!['#', 'J', 'L', '-'],
            &SOUTH => vec!['#', '7', 'F', '-'],
            &EAST => vec!['#', 'F', 'L', '|'],
            &WEST => vec!['#', 'J', '7', '|'],
            _ => vec![],
        };

        self.grid.get(&goal).is_none_or(|v| blocking.contains(v))
    }

    fn is_forced(&self, c: &Coordinate, dir: &Coordinate) -> bool {
        let goal = *c + *dir;

        let allowing = match dir {
            &NORTH => vec!['7', 'F', '|'],
            &SOUTH => vec!['J', 'L', '|'],
            &EAST => vec!['J', '7', '-'],
            &WEST => vec!['F', 'L', '-'],
            _ => vec![],
        };

        self.grid.get(&goal).is_some_and(|v| allowing.contains(v))
    }

    fn candidate(&self) -> Option<Coordinate> {
        let mut best: Option<(usize, Coordinate)> = None;
        for y in 0..self.grid.height {
            for x in 0..self.grid.width {
                let c = Coordinate::new(y as i32, x as i32);
                if *self.grid.get(&c).unwrap() != '.' {
                    continue;
                }

                let n = self.deduce(&c).len();

                // 0 = contradiction (branch dies at once), 2 = can't do better
                if n <= 2 {
                    return Some(c);
                }

                if best.as_ref().is_none_or(|(bn, _)| n < *bn) {
                    best = Some((n, c));
                }
            }
        }

        best.map(|(_, c)| c)
    }

    fn is_single_loop(&self) -> bool {
        let total = self.grid.values().filter(|c| **c != '#').count();
        let start = self.grid.first(|c| *c != '#' && *c != '.').unwrap();
        let mut seen: HashSet<Coordinate> = HashSet::new();

        if let Some(count) = self.find_loop(&start, &mut seen)
            && count == total
        {
            true
        } else {
            false
        }
    }

    fn has_small_cycle(&self, total: usize) -> bool {
        let mut seen: HashSet<Coordinate> = HashSet::new();

        for y in 0..self.grid.height {
            for x in 0..self.grid.width {
                let start = Coordinate::new(y as i32, x as i32);

                if let Some(count) = self.find_loop(&start, &mut seen)
                    && count < total
                {
                    return true;
                }
            }
        }

        false
    }

    fn find_loop(&self, start: &Coordinate, visited: &mut HashSet<Coordinate>) -> Option<usize> {
        let Some([entry, _]) = openings(*self.grid.get(&start).unwrap()) else {
            return None;
        };
        if !visited.insert(*start) {
            return None;
        }

        let mut prev = *start + entry;
        let mut curr = *start;
        let mut count = 0;

        while let Some(next) = self.next(&curr, &prev) {
            count += 1;

            if next == *start {
                // closed a loop only if start really opens back toward curr
                if self.next(&start, &curr).is_some() {
                    return Some(count);
                }
                break;
            }
            if !visited.insert(next) {
                break;
            }

            prev = curr;
            curr = next;
        }
        None
    }
}

fn main() {
    let input = fs::read_to_string("inputs/09.txt").unwrap();
    advent_of_code::solve(1, &input, part_one);
    advent_of_code::solve(2, &input, part_two);
}

#[cfg(test)]
mod tests {

    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("F-7\n|#|\nL-J", 50104)]
    #[case("F-7#F7\nL.....\nF..JF.\nL..7..\nF.....\nL-J#LJ", 290521)]
    #[case(
        "F7F-.....7\n|||F..|L..\n..||FJL-..\n...LJF-..J\nL..7#L..-7\nF..JF-.F7|\n|F7#L..|||\n|||F...JLJ\n||||..---7\nLJLJL----J",
        1853455
    )]
    fn print_cost_test(#[case] input: &str, #[case] goal: u64) {
        let grid = Board::new(input);
        assert_eq!(goal, grid.cost());
    }

    #[test]
    fn part_one_one_test() {
        let input = fs::read_to_string("examples/09_01.txt").unwrap();
        assert_eq!(Some(290521), part_one(&input));
    }

    #[test]
    fn part_one_two_test() {
        let input = fs::read_to_string("examples/09_02.txt").unwrap();
        assert_eq!(Some(1853455), part_one(&input));
    }

    #[test]
    fn part_two_one_test() {
        let input = fs::read_to_string("examples/09_01.txt").unwrap();
        assert_eq!(Some(662985), part_two(&input));
    }

    #[test]
    fn part_two_two_test() {
        let input = fs::read_to_string("examples/09_02.txt").unwrap();
        assert_eq!(Some(2663193), part_two(&input));
    }
}
