use core::panic;
use std::{collections::HashMap, fmt::Debug};

#[derive(Clone, Debug)]
enum Location {
    Literal(String, i32, i32),
    RelativeTo(String, String, i32, i32),
    Between(String, String, String),
}

type Locations = HashMap<String, Location>;

fn parse_location(l: &str) -> Location {
    if let Some((name, others)) = l.split_once(" is between ") {
        let (a, b) = others.split_once(" and ").unwrap();
        Location::Between(name.to_string(), a.to_string(), b.to_string())
    } else if let Some((name, position_str)) = l.split_once(" is at ") {
        let (x, y) = parse_position(position_str);
        Location::Literal(name.to_string(), x, y)
    } else if let Some((name, from_str)) = l.split_once(" is ") {
        let (diff_str, other_location) = from_str.split_once(" from ").unwrap();
        let (xd, yd) = parse_position(diff_str);
        Location::RelativeTo(name.to_string(), other_location.to_string(), xd, yd)
    } else {
        panic!("Cannot parse {}", l);
    }
}

fn parse_position(diff_str: &str) -> (i32, i32) {
    let (x, y) = diff_str.split_once(",").unwrap();
    (x.parse().unwrap(), y.parse().unwrap())
}

fn parse_input(input: &str) -> Locations {
    let mut locations: Locations = HashMap::new();

    for l in input.lines() {
        let l = parse_location(l);
        match l.clone() {
            Location::RelativeTo(name, _, _, _) => {
                locations.insert(name, l);
            }
            Location::Between(name, loc1, loc2) => {
                locations.insert(name, l);
                // locations.entry(loc1).or_default();
                // locations.entry(loc2).or_default();
            }

            Location::Literal(name, _, _) => {
                locations.insert(name, l);
            }
        }
    }

    locations
}

fn resolve_locations(locations: HashMap<String, Location>) -> HashMap<String, (i32, i32)> {
    let mut resolved: HashMap<String, (i32, i32)> = HashMap::new();
    let mut queue: Vec<(String, Location)> = Vec::new();
    for (name, loc) in locations {
        if let Location::Literal(_, x, y) = loc {
            resolved.insert(name, (x, y));
        } else {
            queue.push((name, loc))
        }
    }

    while !queue.is_empty() {
        let mut next: Vec<(String, Location)> = Vec::new();

        for (name, loc) in &queue {
            match loc {
                Location::RelativeTo(_, other, x, y) => {
                    if let Some(other) = resolved.get(other) {
                        resolved.insert(name.to_string(), (x + other.0, y + other.1));
                    } else {
                        next.push((name.to_string(), loc.clone()));
                    }
                }
                Location::Between(_, other1, other2) => {
                    if let Some(other1) = resolved.get(other1) {
                        if let Some(other2) = resolved.get(other2) {
                            resolved.insert(
                                name.to_string(),
                                ((other1.0 + other2.0) / 2, (other1.1 + other2.1) / 2),
                            );
                        } else {
                            next.push((name.to_string(), loc.clone()));
                        }
                    } else {
                        next.push((name.to_string(), loc.clone()));
                    }
                }
                _ => (),
            }
        }
        if next.len() == queue.len() {
            break;
        }
        queue = next;
    }
    resolved
}

// What are the coordinates of the SHOVEL?
pub fn part_1(input: &str) -> String {
    let locations = parse_input(input);
    let resolved = resolve_locations(locations);

    let (x, y) = resolved.get("SHOVEL").unwrap();
    let out = format!("{},{}", x, y);
    out
}

pub fn part_2(input: &str) -> usize {
    0
}

#[cfg(test)]
mod tests {
    use crate::util::util::load_input;

    use super::*;

    const EXAMPLE_INPUT_1: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn test_part_1_example() {
        assert_eq!(part_1(EXAMPLE_INPUT_1), "10185,13797");
    }

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(&load_input("inputs/2026/day_7")), "15286,14726");
    }

    #[test]
    fn test_part_2_example() {
        assert_eq!(part_2(EXAMPLE_INPUT_1), 0);
    }

    // #[test]
    // fn test_part_2() {
    //     assert_eq!(part_2(&load_input("inputs/2026/day_7")), 0);
    // }
}
