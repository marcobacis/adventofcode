use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs,
};

use nalgebra::{Matrix2x3, Matrix3, Matrix3x1};


fn part_one(input: &str) -> Option<u32> {
    let graph = parse_graph(input);
    let (grid,_) = lay_out_grid(graph);

    let size = grid.iter().map(|v| v.0.0).max().unwrap();
    let center = grid.get(&(size/2, size/2)).unwrap();
    Some(*center as u32)
}

fn part_two(input: &str, c: &Vec<(usize, usize, usize)>, target: usize) -> Option<String> {
    let graph = parse_graph(input);
    let (_, grid) = lay_out_grid(graph);

    let p1 = grid.get(&c[0].0).unwrap();    
    let p2 = grid.get(&c[1].0).unwrap();    
    let p3 = grid.get(&c[2].0).unwrap();    
    let t = grid.get(&target).unwrap();

    let src  = Matrix3::new(
        p1.0 as f32, p2.0 as f32, p3.0 as f32,
        p1.1 as f32, p2.1 as f32, p3.1 as f32,
        1f32,1f32,1f32
    );
    let inv_src = src.try_inverse().unwrap();

    let constraints = Matrix2x3::new(
        c[0].1 as f32, c[1].1  as f32, c[2].1  as f32,
        c[0].2 as f32, c[1].2  as f32, c[2].2  as f32
    );

    let transform = constraints * inv_src;

    let target = Matrix3x1::new(t.0 as f32, t.1 as f32, 1f32);

    let result = transform * target;

    Some(format!("{},{}", result[(0,0)] as u32, result[(1,0)] as u32))
}

fn parse_graph(input: &str) -> HashMap<usize, HashSet<usize>> {
    let mut graph: HashMap<usize, HashSet<usize>> = HashMap::new();
    for line in input.lines() {
        let (n, list) = line.split_once("-").unwrap();
        let n: usize = n.parse().unwrap();
        let list: Vec<usize> = list.split(",").map(|l| l.parse().unwrap()).collect();

        for l in list {
            graph
                .entry(n)
                .and_modify(|e| {
                    e.insert(l);
                })
                .or_insert(HashSet::from([l]));
            graph
                .entry(l)
                .and_modify(|e| {
                    e.insert(n);
                })
                .or_insert(HashSet::from([n]));
        }
    }
    graph
}

fn lay_out_grid(graph: HashMap<usize, HashSet<usize>>) -> (HashMap<(i32, i32), usize>, HashMap<usize, (i32, i32)>) {
    let corner = find_corner(&graph);

    let mut positions: HashMap<usize, (i32, i32)> = HashMap::new();
    let mut grid: HashMap<(i32, i32), usize> = HashMap::new();
    let mut queue = VecDeque::new();
    let mut visited = HashSet::new();

    // First corner
    positions.insert(corner, (0, 0));
    grid.insert((0, 0), corner);
    for n in graph.get(&corner).unwrap() {
        queue.push_front(n);
    }
    visited.insert(corner);

    while !queue.is_empty() {
        let curr = queue.pop_back().unwrap();
        if visited.contains(curr) {
            continue;
        }
        visited.insert(*curr);

        let adj = graph.get(&curr).unwrap();
        let pos: Vec<_> = adj.iter().map(|v| (v, positions.get(v))).collect();

        let positioned: Vec<_> = pos.iter().filter_map(|&(_, coord)| coord).collect();

        let max_y = positioned.iter().map(|(y, _)| *y).max().unwrap();
        let max_x = positioned.iter().map(|(_, x)| *x).max().unwrap();

        if positioned.len() == 2 {
            let new_coord: (i32, i32) = (max_y, max_x);
            positions.insert(*curr, new_coord);
            grid.insert(new_coord, *curr);
        } else if positioned.len() == 1 {
            let &(y, x) = positioned[0];
            let new_coord = if y == 0 && x == 0 {
                if grid.contains_key(&(0, 1)) {
                    (1, 0)
                } else {
                    (0, 1)
                }
            } else if y == 0 {
                (0, x + 1)
            } else {
                (y + 1, 0)
            };
            positions.insert(*curr, new_coord);
            grid.insert(new_coord, *curr);
        }

        for v in adj {
            queue.push_front(v);
        }
    }
    (grid, positions)
}

fn find_corner(graph: &HashMap<usize, HashSet<usize>>) -> usize {
    *graph
        .iter()
        .filter(|(_, adj)| adj.len() == 2)
        .next()
        .unwrap()
        .0
}


fn main() {
    let input = fs::read_to_string("inputs/06.txt").unwrap();
    advent_of_code::solve(1, &input, part_one);

    let constraints = vec![
            (1, 47, 30),
            (2, 29, 59),
            (3, 56, 35),
        ];
    advent_of_code::solve(2, &input, |input|  part_two(input, &constraints, 2026));
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn part_one_test() {
        let input = fs::read_to_string("examples/06.txt").unwrap();
        assert_eq!(Some(6), part_one(&input));
    }

    #[test]
    fn part_two_test() {
        let input: String = fs::read_to_string("examples/06.txt").unwrap();
        let constraints = vec![
            (1, 11, 20),
            (2, 10, 22),
            (3, 12, 20),
        ];
        assert_eq!(Some("12,22".to_string()), part_two(&input, &constraints, 7));
    }
}
