use std::{collections::HashSet, fs};

use advent_of_code::{coordinate::Coordinate, grid::Grid};

fn part_one(input: &str) -> Option<u32> {
    let grid = Grid::new_chars(input);
    let trees: HashSet<Coordinate> = HashSet::from_iter(grid.find_all('#'));

    let mut squares = 0;
    for Coordinate { y, x } in &trees {
        let max_distance = std::cmp::min(grid.height as i32 - y, grid.width as i32 - x);
        for i in 1..max_distance {
            let yy = Coordinate::new(y + i, *x);
            let xx = Coordinate::new(*y, x + i);
            let yx = Coordinate::new(y + i, x + i);

            if trees.contains(&yy) && trees.contains(&xx) && trees.contains(&yx) {
                squares += 1;
            }
        }
    }
    Some(squares)
}

fn part_two(input: &str) -> Option<u32> {
    let grid = Grid::new_chars(input);
    let trees: HashSet<Coordinate> = HashSet::from_iter(grid.find_all('#'));

    let mut squares = 0;
    for Coordinate { y, x } in &trees {
        for x0 in 0..(*x as usize) {
            for x1 in (*x as usize)..grid.width {
                let x0 = x0 as i32;
                let x1 = x1 as i32;

                let diff = x - x0 as i32;
                let size = (x1 - x0) as i32;
                if size < 1 {
                    continue;
                }
                let c1 = Coordinate::new( y + diff, x1);
                let c2 = Coordinate::new( y + size, x1 - diff);
                let c3 = Coordinate::new( y + size - diff, x0);

                if trees.contains(&c1) &&trees.contains(&c2) && trees.contains(&c3) {
                    squares += 1;
                }
            }
        }
    }
    Some(squares)
}

fn main() {
    let input = fs::read_to_string("inputs/03.txt").unwrap();
    advent_of_code::solve(1, &input, part_one);
    advent_of_code::solve(2, &input, part_two);
}

#[cfg(test)]
mod tests {

    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("#...#\n.....\n.....\n.....\n#...#", 1)]
    #[case(".#..#\n.....\n.....\n.#..#\n.....", 1)]
    #[case(".....\n.....\n.##..\n.##..\n.....", 1)]
    #[case("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 1)]
    #[case("#..#\n.##.\n.##.\n#..#", 2)]
    #[case("#...#\n.....\n..#.#\n.....\n#.#.#", 2)]
    #[case("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#", 2)]
    #[case(".##..\n.##.#\n.....\n#.##.\n..##.", 2)]
    #[case("#.#.#\n.....\n#.#.#\n.....\n#.#.#", 5)]
    #[case("#####\n#####\n#####\n#####\n#####", 30)]
    fn part_one_test(#[case] grid: &str, #[case] squares: u32) {
        assert_eq!(Some(squares), part_one(&grid));
    }

    #[rstest]
    #[case("#...#\n.....\n.....\n.....\n#...#", 1)]
    #[case(".#...\n....#\n.....\n#....\n...#.", 1)]
    #[case("..#..\n.....\n#...#\n.....\n..#..", 1)]
    #[case("....#..\n.......\n#......\n.......\n......#\n.......\n..#....", 1)]
    #[case("#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#", 6)]
    #[case("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..", 6)]
    #[case("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 5)]
    #[case("#######\n#######\n#######\n#######\n#######\n#######\n#######", 196)]
    fn part_two_test(#[case] grid: &str, #[case] squares: u32) {
        assert_eq!(Some(squares), part_two(&grid));
    }
}
