use std::{
    collections::{HashMap, HashSet}, fs,
};

fn part_one(input: &str) -> Option<u32> {
    // Create graph

    let graph = parse_graph(input);

    let vertices : Vec<usize> = graph.keys().cloned().collect();

    // Get all distances using floyd-warshall
    let size = *vertices.iter().max().unwrap() + 1;
    let mut dist: Vec<Vec<usize>> = vec![vec![usize::MAX; size]; size];

    for (v1, list) in graph {
        for v2 in list {
            dist[v1][v2] = 1;
        }
    }
    for &v in &vertices {
        dist[v][v] = 0;
    }
    for &k in &vertices {
        println!("{}", k);
        for &i in &vertices {
            for &j in &vertices {
                let new_distance = dist[i][k].saturating_add(dist[k][j]);
                if dist[i][j] > new_distance {
                    dist[i][j] = new_distance;
                }
            }
        }
    }

    // println!("{:?}", dist);

    let eccentricities : Vec<_> = dist.iter()
        .map(|distances| distances.iter().filter(|d| **d != usize::MAX).max().unwrap_or(&usize::MAX)).collect();

    // println!("{:?}", eccentricities);

    let center = eccentricities.iter().enumerate().min_by_key(|(_,d)| **d).unwrap().0;

    Some(center as u32)
}

fn part_two(input: &str) -> Option<u32> {
    None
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

fn main() {
    let input = fs::read_to_string("inputs/06.txt").unwrap();
    advent_of_code::solve(1, &input, part_one);
    advent_of_code::solve(2, &input, part_two);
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
        let input = fs::read_to_string("examples/06.txt").unwrap();
        assert_eq!(None, part_two(&input));
    }
}
