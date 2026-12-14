use core::panic;
use std::{
    collections::{HashMap, HashSet},
    fmt::Debug,
};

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
    let n = variable_indices.len();
    let mut grid_x: Vec<Vec<f64>> = vec![vec![0.0; n + 1]; locations.len()];
    let mut grid_y: Vec<Vec<f64>> = vec![vec![0.0; n + 1]; locations.len()];

    for (i, l) in locations.iter().enumerate() {
        match &l.relation {
            Relation::Literal { x, y } => {
                let j = *variable_indices.get(&l.name).unwrap();
                grid_x[i][j] = 1.0;
                grid_x[i][n] = *x as f64;

                grid_y[i][j] = 1.0;
                grid_y[i][n] = *y as f64;
            }
            Relation::RelativeTo { other, dx, dy } => {
                let j = *variable_indices.get(&l.name).unwrap();
                let k = *variable_indices.get(&other).unwrap();
                grid_x[i][j] += 1.0;
                grid_x[i][k] += -1.0;
                grid_x[i][n] += *dx as f64;

                grid_y[i][j] += 1.0;
                grid_y[i][k] += -1.0;
                grid_y[i][n] += *dy as f64;
            }
            Relation::Between { a, b } => {
                let j = *variable_indices.get(&l.name).unwrap();
                let k = *variable_indices.get(&a).unwrap();
                let l = *variable_indices.get(&b).unwrap();
                grid_x[i][j] += 2.0;
                grid_x[i][k] += -1.0;
                grid_x[i][l] += -1.0;

                grid_y[i][j] += 2.0;
                grid_y[i][k] += -1.0;
                grid_y[i][l] += -1.0;
            }
        }
    }

    let pivot_cols_x = reduced_row_echelon_form(&mut grid_x);
    let pivot_cols_y = reduced_row_echelon_form(&mut grid_y);

    let target_col = *variable_indices.get(&"X".to_string()).unwrap();
    let x_i = pivot_cols_x.iter().position(|c| *c == target_col).unwrap();
    let y_i = pivot_cols_y.iter().position(|c| *c == target_col).unwrap();

    let out = format!(
        "{},{}",
        grid_x[x_i][n].round() as i64,
        grid_y[y_i][n].round() as i64
    );
    out
}

// Transform m x n matrix into reduced row-echelon form
fn reduced_row_echelon_form(grid: &mut [Vec<f64>]) -> Vec<usize> {
    if grid.is_empty() || grid[0].is_empty() {
        return vec![];
    }
    let m = grid.len();
    let n = grid[0].len();
    let mut pivot_row = 0;
    let epsilon = 1e-9;
    let mut pivot_columns = Vec::new();

    for col in 0..(n - 1) {
        // Find next pivot
        let i_max = grid[pivot_row..]
            .iter()
            .enumerate()
            .max_by(|(_, row_a), (_, row_b)| row_a[col].abs().total_cmp(&row_b[col].abs()))
            .map(|(i, _)| pivot_row + i);

        let Some(i_max) = i_max else {
            break;
        };

        if grid[i_max][col].abs() < epsilon {
            // No pivot in this column
            continue;
        }

        // Swap pivot into position
        grid.swap(pivot_row, i_max);

        let pivot = grid[pivot_row][col];

        // Normalize pivot row
        for j in 0..n {
            grid[pivot_row][j] /= pivot;
        }

        // Eliminate this column from every other row
        for i in 0..m {
            if i == pivot_row {
                continue;
            }
            let factor = grid[i][col];
            if factor.abs() < epsilon {
                continue;
            }

            for j in 0..n {
                grid[i][j] -= factor * grid[pivot_row][j];
            }
        }

        pivot_row += 1;
        pivot_columns.push(col);

        if pivot_row == grid.len() {
            break;
        }
    }

    pivot_columns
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
