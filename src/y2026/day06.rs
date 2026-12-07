use core::panic;
use std::collections::{HashMap, VecDeque};

// What is the ID of the light which is exactly in the middle of the grid?
pub fn part_1(input: &str) -> usize {
    let mut edges: HashMap<usize, Vec<usize>> = HashMap::new();

    for line in input.lines() {
        let mut l = line.split('-');
        let from = l.next().unwrap().parse::<usize>().unwrap();
        for to in l.next().unwrap().split(",") {
            let to = to.parse::<usize>().unwrap();
            edges.entry(from).or_default().push(to);
            edges.entry(to).or_default().push(from);
        }
    }

    // nodes at corners of a square grid have 2 edges
    // start BFS from all nodes
    // the last visited node is in the middle
    let mut frontier: VecDeque<usize> = edges
        .iter()
        .filter(|(_, to)| to.len() == 2)
        .map(|(from, _)| *from)
        .collect();

    let mut visited = vec![false; edges.keys().max().unwrap() + 1];
    while let Some(from) = frontier.pop_front() {
        // visited.insert(from);
        visited[from] = true;
        for &to in &edges[&from] {
            // if visited.insert(to) {
            if !visited[to] {
                visited[to] = true;
                frontier.push_back(to);
            }
        }
        if frontier.is_empty() {
            // We are on the last node
            return from;
        }
    }

    panic!("No solution found");
}

pub fn part_2(input: &str) -> usize {
    0
}

#[cfg(test)]
mod tests {
    use crate::util::util::load_input;

    use super::*;

    const EXAMPLE_INPUT_1: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn test_part_1_example() {
        assert_eq!(part_1(EXAMPLE_INPUT_1), 6);
    }

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(&load_input("inputs/2026/day_6")), 538);
    }

    #[test]
    fn test_part_2_example() {
        assert_eq!(part_2(EXAMPLE_INPUT_1), 0);
    }

    // #[test]
    // fn test_part_2() {
    //     assert_eq!(part_2(&load_input("inputs/2026/day_6")), 0);
    // }
}
