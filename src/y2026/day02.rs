use core::panic;
use std::collections::{HashMap, HashSet};

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Waypoint {
    fn variant_count() -> usize {
        6
    }

    fn from(c: &char) -> Waypoint {
        match c {
            'r' => Waypoint::Red,
            'o' => Waypoint::Orange,
            'y' => Waypoint::Yellow,
            'g' => Waypoint::Green,
            'b' => Waypoint::Blue,
            'v' => Waypoint::Violet,
            _ => panic!("Unrecognized waypoint character '{}'", c),
        }
    }

    fn to_number(&self) -> usize {
        match self {
            Waypoint::Red => 1,
            Waypoint::Orange => 2,
            Waypoint::Yellow => 3,
            Waypoint::Green => 4,
            Waypoint::Blue => 5,
            Waypoint::Violet => 6,
        }
    }
    fn from_number(num: usize) -> Waypoint {
        match num {
            1 => Waypoint::Red,
            2 => Waypoint::Orange,
            3 => Waypoint::Yellow,
            4 => Waypoint::Green,
            5 => Waypoint::Blue,
            6 => Waypoint::Violet,
            _ => panic!("Unrecognized waypoint number '{}'", num),
        }
    }

    fn distance(&self, other: &Waypoint) -> usize {
        let v1 = self.to_number();
        let v2 = other.to_number();

        if v2 > v1 {
            v2 - v1
        } else {
            Waypoint::variant_count() - (v1 - v2)
        }
    }

    fn next_furthest_step(&self, keys: HashSet<&Waypoint>) -> Option<Waypoint> {
        let current_num = self.to_number();
        let mut next_num = current_num - 1;

        while next_num != current_num {
            if next_num == 0 {
                next_num = Waypoint::variant_count();
            }
            let candidate = Waypoint::from_number(next_num);
            if keys.contains(&candidate) {
                return Some(candidate);
            }
            next_num -= 1;
        }

        return None;
    }
}

// What distance would the program cause the robot to travel?
pub fn part_1(input: &str) -> usize {
    let chars = parse_instructions(input);

    chars.windows(2).map(|w| w[0].distance(&w[1])).sum()
}

fn parse_instructions(input: &str) -> Vec<Waypoint> {
    let mut chars = Vec::from([Waypoint::from(&'r')]);
    chars.append(&mut input.trim().chars().map(|c| Waypoint::from(&c)).collect());
    chars
}

// Rearrange the program so that each instruction moves the robot as far as possible
pub fn part_2(input: &str) -> usize {
    let chars = parse_instructions(input);
    let mut waypoint_counts: HashMap<Waypoint, usize> = HashMap::new();
    for c in chars {
        waypoint_counts
            .entry(c)
            .and_modify(|c| *c += 1)
            .or_insert(1);
    }
    // Robot starts at Red
    let mut current = Waypoint::Red;
    let mut result =
        (waypoint_counts.remove_entry(&current).unwrap().1 - 1) * Waypoint::variant_count();

    while waypoint_counts.len() > 0 {
        if let Some(next) = current.next_furthest_step(waypoint_counts.keys().collect()) {
            result +=
                (waypoint_counts.remove_entry(&next).unwrap().1 - 1) * Waypoint::variant_count();
            result += current.distance(&next);
            current = next;
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use crate::util::util::load_input;

    use super::*;

    const EXAMPLE_INPUT_1: &str = "obbvb";

    #[test]
    fn test_part_1_example() {
        assert_eq!(part_1(EXAMPLE_INPUT_1), 16);
        assert_eq!(part_1("roygbv"), 11);
        assert_eq!(part_1("vbgyor"), 30);
        assert_eq!(part_1("vvvvvv"), 35);
    }

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(&load_input("inputs/2026/day_2")), 3368);
    }

    #[test]
    fn test_part_2_example() {
        assert_eq!(part_2("rybryb"), 32);
        assert_eq!(part_2("vrvbvg"), 33);
        assert_eq!(part_2("groovyyoyo"), 55);
        assert_eq!(part_2("roygbvroygbvroygbv"), 103);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2(&load_input("inputs/2026/day_2")), 0);
    }
}
