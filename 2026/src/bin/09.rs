use std::{collections::HashSet, fs};

use advent_of_code::{
    coordinate::{Coordinate, EAST, NORTH, SOUTH, WEST},
    grid::Grid,
};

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

fn cost(grid: &Grid<char>) -> u64 {
    let mut cost = 0;
    for y in 0..grid.height {
        for x in 0..grid.width {
            let base = base_print_cost(grid.get(&Coordinate::new(y as i32, x as i32)).unwrap());
            let factor = 1 + (y + x * 1000) as u64;
            cost += base * factor;
        }
    }
    cost
}

trait PCB {
    fn deduce(&self, c: &Coordinate) -> Vec<char>;
    fn is_blocked(&self, c: &Coordinate, dir: &Coordinate) -> bool;
    fn is_forced(&self, c: &Coordinate, dir: &Coordinate) -> bool;
}

impl PCB for Grid<char> {
    fn deduce(&self, c: &Coordinate) -> Vec<char> {
        let value = self.get(&c).unwrap();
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
            [false, false, false, false] =>vec!['|', '-', 'F', '7', 'L', 'J'],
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
            [false, false, true, false] => vec!['|','F','7'],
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

        self.get(&goal).is_none_or(|v| blocking.contains(v))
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

        self.get(&goal).is_some_and(|v| allowing.contains(v))
    }
}

fn part_one(input: &str) -> Option<u64> {
    let mut grid = Grid::new_chars(input);

    loop {
        let mut deduced = 0;

        for y in 0..grid.height {
            for x in 0..grid.width {
                let c = Coordinate::new(y as i32, x as i32);

                let d = grid.deduce(&c);
                if d.len() == 1 {
                    grid.set(&c, d[0]);
                    deduced += 1;
                }
            }
        }

        if deduced == 0 {
            break;
        }
    }

    Some(cost(&grid))
}

fn part_two(input: &str) -> Option<u64> {
    None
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
        let grid = Grid::new_chars(input);
        assert_eq!(goal, cost(&grid));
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
