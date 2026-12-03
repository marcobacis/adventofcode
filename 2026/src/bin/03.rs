use std::fs;

use advent_of_code::{coordinate::Coordinate, grid::Grid};

fn part_one(input: &str) -> Option<u32> {
    let grid = Grid::new_chars(input);

    let mut squares = 0;
    for y in 0..grid.height {
        for x in 0..grid.width {
            if *grid.get(&Coordinate::new(y as i32, x as i32)).unwrap() != '#' {
                continue;
            }

            let max_distance = std::cmp::min(grid.height - y, grid.width - x);
            for i in 1..max_distance {
                let yy = grid.get(&Coordinate::new((y + i) as i32, x as i32)).unwrap();
                let xx = grid.get(&Coordinate::new(y as i32, (x + i) as i32)).unwrap();
                let yx = grid.get(&Coordinate::new((y+i) as i32, (x+i) as i32)).unwrap();

                if *xx == '#' && *yy == '#' && *yx == '#' {
                    squares += 1;
                }
            }
        }
    }
    Some(squares)
}

fn part_two(input: &str) -> Option<u32> {
    None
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

    // #[rstest]
    // #[case("#...#\n.....\n.....\n.....\n#...#", 1)]
    // #[case(".#...\n....#\n.....\n#....\n...#.", 1)]
    // #[case("..#..\n.....\n#...#\n.....\n..#..", 1)]
    // #[case("....#..\n.......\n#......\n.......\n......#\n.......\n..#....", 1)]
    // #[case("#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#", 6)]
    // #[case("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..", 6)]
    // #[case("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 5)]
    // #[case("#######\n#######\n#######\n#######\n#######\n#######\n#######", 196)]
    // fn part_two_test(#[case] grid: &str, #[case] squares: u32) {
    //     assert_eq!(Some(squares), part_two(&grid));
    // }

}