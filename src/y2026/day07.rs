use std::{collections::HashMap, fmt::Debug};

use crate::util::matrix::Matrix;

#[derive(Debug)]
struct Location {
    name: String,
    relation: Relation,
}

#[derive(Debug)]
enum Relation {
    Literal { x: i32, y: i32 },
    RelativeTo { other: String, dx: i32, dy: i32 },
    Between { a: String, b: String },
}

impl Location {
    fn names(&self) -> Vec<&String> {
        match &self.relation {
            Relation::Literal { x: _, y: _ } => vec![&self.name],
            Relation::RelativeTo {
                other,
                dx: _,
                dy: _,
            } => {
                vec![&self.name, other]
            }
            Relation::Between { a, b } => vec![&self.name, a, b],
        }
    }
}

fn parse_location(l: &str) -> Location {
    let (name, relation_str) = l.split_once(" is ").unwrap();

    let relation = if let Some(others) = relation_str.strip_prefix("between ") {
        let (a, b) = others.split_once(" and ").unwrap();
        Relation::Between {
            a: a.to_string(),
            b: b.to_string(),
        }
    } else if let Some(position_str) = relation_str.strip_prefix("at ") {
        let (x, y) = parse_position(position_str);
        Relation::Literal { x, y }
    } else {
        let (diff_str, other_location) = relation_str.split_once(" from ").unwrap();
        let (dx, dy) = parse_position(diff_str);
        Relation::RelativeTo {
            other: other_location.to_string(),
            dx,
            dy,
        }
    };

    Location {
        name: name.to_string(),
        relation,
    }
}

fn parse_position(diff_str: &str) -> (i32, i32) {
    let (x, y) = diff_str.split_once(",").unwrap();
    (x.parse().unwrap(), y.parse().unwrap())
}

// For part 1, simple approach where we fill in equations with known locations
fn resolve_locations(locations: &[Location]) -> HashMap<String, (i32, i32)> {
    let mut resolved: HashMap<String, (i32, i32)> = HashMap::new();
    let mut queue: Vec<&Location> = Vec::new();
    for loc in locations {
        if let Relation::Literal { x, y } = loc.relation {
            resolved.insert(loc.name.to_string(), (x, y));
        } else {
            queue.push(&loc)
        }
    }

    while !queue.is_empty() {
        let mut next: Vec<&Location> = Vec::new();

        for loc in &queue {
            if !try_resolve(loc, &mut resolved) {
                next.push(loc)
            }
        }
        if next.len() == queue.len() {
            break;
        }
        queue = next;
    }
    resolved
}

fn try_resolve(loc: &&Location, resolved: &mut HashMap<String, (i32, i32)>) -> bool {
    match &loc.relation {
        Relation::RelativeTo { other, dx, dy } => {
            if let Some((x, y)) = resolved.get(other) {
                resolved.insert(loc.name.to_string(), (x + dx, y + dy));
                return true;
            }
        }
        Relation::Between { a, b } => {
            if let Some(((a_x, a_y), (b_x, b_y))) = resolved.get(a).zip(resolved.get(b)) {
                resolved.insert(loc.name.to_string(), ((a_x + b_x) / 2, (a_y + b_y) / 2));
                return true;
            }
        }
        _ => (),
    }
    false
}

// What are the coordinates of the SHOVEL?
pub fn part_1(input: &str) -> String {
    let locations: Vec<Location> = input.lines().map(parse_location).collect();
    let resolved = resolve_locations(&locations);

    let (x, y) = resolved.get("SHOVEL").unwrap();
    let out = format!("{},{}", x, y);
    out
}

pub fn part_2(input: &str) -> String {
    let locations: Vec<Location> = input.lines().map(parse_location).collect();
    let mut variable_indices: HashMap<&String, usize> = HashMap::new();
    for l in &locations {
        for n in l.names() {
            if !variable_indices.contains_key(n) {
                let index = variable_indices.len();
                variable_indices.insert(n, index);
            }
        }
    }
    let variable_count = variable_indices.len();

    let mut matrix = build_matrix(&locations, &variable_indices);
    let pivot_cols = matrix.reduced_row_echelon_form(variable_count);

    let target_col = variable_indices[&"X".to_string()];
    let x = matrix
        .unique_variable_value(target_col, variable_count, variable_count, &pivot_cols)
        .unwrap();
    let y = matrix
        .unique_variable_value(target_col, variable_count, variable_count + 1, &pivot_cols)
        .unwrap();

    format!("{},{}", x.round() as i64, y.round() as i64)
}

// Build augmented matrix with 2 rhs columns: one for x, one for y
fn build_matrix(
    locations: &Vec<Location>,
    variable_indices: &HashMap<&String, usize>,
) -> Matrix<f64> {
    let n = variable_indices.len();
    let mut matrix = Matrix::new(locations.len(), n + 2, 0.0);

    for (i, l) in locations.iter().enumerate() {
        let j = *variable_indices.get(&l.name).unwrap();
        match &l.relation {
            Relation::Literal { x, y } => {
                matrix[(i, j)] += 1.0;
                matrix[(i, n)] = *x as f64;
                matrix[(i, n + 1)] = *y as f64;
            }
            Relation::RelativeTo { other, dx, dy } => {
                let k = variable_indices[other];
                matrix[(i, j)] += 1.0;
                matrix[(i, k)] -= 1.0;
                matrix[(i, n)] += *dx as f64;
                matrix[(i, n + 1)] += *dy as f64;
            }
            Relation::Between { a, b } => {
                let k = variable_indices[a];
                let l = variable_indices[b];
                matrix[(i, j)] += 2.0;
                matrix[(i, k)] -= 1.0;
                matrix[(i, l)] -= 1.0;
            }
        }
    }

    matrix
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
    fn test_part_2() {
        assert_eq!(part_2(&load_input("inputs/2026/day_7")), "11719,14667");
    }
}
