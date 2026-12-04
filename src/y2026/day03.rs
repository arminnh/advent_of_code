use std::collections::HashSet;

// How many squares does the grid contain?
pub fn part_1(input: &str) -> usize {
    // Sparse matrix of trees
    let trees = parse_input(input);

    let mut result = 0;
    for (x, row) in trees.iter().enumerate() {
        for (y, tree) in row.iter().enumerate() {
            if *tree {
                result += count_squares(x, y, &trees);
            }
        }
    }
    result
}

fn parse_input(input: &str) -> Vec<Vec<bool>> {
    input
        .lines()
        .map(|line| line.chars().map(|c| c == '#').collect())
        .collect()
}

// Count squares starting from the given position in the grid
fn count_squares(x: usize, y: usize, grid: &[Vec<bool>]) -> usize {
    let mut result = 0;
    for (next_y, tree) in grid[x].iter().enumerate().skip(y + 1) {
        if *tree {
            let length = next_y - y;
            let next_x = x + length;
            if next_x < grid.len() && grid[next_x][y] && grid[next_x][next_y] {
                result += 1;
            }
        }
    }
    result
}

// How many squares does the grid contain, including rotated squares?
pub fn part_2(input: &str) -> usize {
    let mut trees = parse_input(input);

    let positions: Vec<(usize, usize)> = trees
        .iter()
        .enumerate()
        .map(|(x, row)| {
            row.iter()
                .enumerate()
                .filter_map(|(y, tree)| if *tree { Some((x, y)) } else { None })
                .collect::<Vec<(usize, usize)>>()
        })
        .flatten()
        .collect();

    let mut result = 0;
    for (i, &(x1, y1)) in positions.iter().enumerate() {
        for &(x2, y2) in positions.iter().skip(i + 1) {
            if square_exists(x1, y1, x2, y2, &trees).unwrap_or_default() {
                result += 1;
            }
        }
        trees[x1][y1] = false; // prevent this one from being counted in other candidates
    }
    result
}

// Check whether square exists by checking the next two points, accounting for rotation
fn square_exists(x1: usize, y1: usize, x2: usize, y2: usize, trees: &[Vec<bool>]) -> Option<bool> {
    let xd = x2.checked_sub(x1)?;
    let yd = y2.checked_sub(y1)?;

    let x3 = x2.checked_add(yd)?;
    let y3 = y2.checked_sub(xd)?;

    let x4 = x3.checked_sub(xd)?;
    let y4 = y3.checked_sub(yd)?;

    Some(
        *trees.get(x3)?.get(y3)?
        && *trees.get(x4)?.get(y4)?
    )

}

#[cfg(test)]
mod tests {
    use crate::util::util::load_input;

    use super::*;

    const EXAMPLE_INPUT_1: &str = "#...#
.....
.....
.....
#...#";

    const EXAMPLE_INPUT_2: &str = ".#..#
.....
.....
.#..#
.....";

    const EXAMPLE_INPUT_3: &str = ".....
.....
.##..
.##..
.....";

    const EXAMPLE_INPUT_4: &str = "#.###
.##.#
##.##
.#.#.
.##.#";

    #[test]
    fn test_part_1_example_1_square() {
        assert_eq!(part_1(EXAMPLE_INPUT_1), 1);
        assert_eq!(part_1(EXAMPLE_INPUT_2), 1);
        assert_eq!(part_1(EXAMPLE_INPUT_3), 1);
        assert_eq!(part_1(EXAMPLE_INPUT_4), 1);
    }

    const EXAMPLE_INPUT_5: &str = "#..#
.##.
.##.
#..#";

    const EXAMPLE_INPUT_6: &str = "#...#
.....
..#.#
.....
#.#.#";

    const EXAMPLE_INPUT_7: &str = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#";

    const EXAMPLE_INPUT_8: &str = ".##..
.##.#
.....
#.##.
..##.";

    const EXAMPLE_INPUT_9: &str = "#.#.#
.....
#.#.#
.....
#.#.#";

    const EXAMPLE_INPUT_10: &str = "#####
#####
#####
#####
#####";

    #[test]
    fn test_part_1_example_2_squares() {
        assert_eq!(part_1(EXAMPLE_INPUT_5), 2);
        assert_eq!(part_1(EXAMPLE_INPUT_6), 2);
        assert_eq!(part_1(EXAMPLE_INPUT_7), 2);
        assert_eq!(part_1(EXAMPLE_INPUT_8), 2);
    }

    #[test]
    fn test_part_1_example_5_squares() {
        assert_eq!(part_1(EXAMPLE_INPUT_9), 5);
    }

    #[test]
    fn test_part_1_example_30_squares() {
        assert_eq!(part_1(EXAMPLE_INPUT_10), 30);
    }

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(&load_input("inputs/2026/day_3")), 320);
    }

    #[test]
    fn test_part_2_example_1_square() {
        assert_eq!(part_2(EXAMPLE_INPUT_1), 1);
        assert_eq!(part_2(EXAMPLE_INPUT_2), 1);
        assert_eq!(part_2(EXAMPLE_INPUT_3), 1);

        assert_eq!(
            part_2(
                "#...#
.....
.....
.....
#...#"
            ),
            1
        );

        assert_eq!(
            part_2(
                ".#...
....#
.....
#....
...#."
            ),
            1
        );

        assert_eq!(
            part_2(
                "..#..
.....
#...#
.....
..#.."
            ),
            1
        );

        assert_eq!(
            part_2(
                "....#..
.......
#......
.......
......#
.......
..#...."
            ),
            1
        );
    }

    #[test]
    fn test_part_2_example_6_squares() {
        assert_eq!(
            part_2(
                "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"
            ),
            6
        );
    }

    #[test]
    fn test_part_2_example_6_squares_2() {
        assert_eq!(
            part_2(
                "..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."
            ),
            6
        );
    }

    #[test]
    fn test_part_2_example_5_squares() {
        assert_eq!(
            part_2(
                "#.###
.##.#
##.##
.#.#.
.##.#"
            ),
            5
        );
    }

    #[test]
    fn test_part_2_example_196_squares() {
        assert_eq!(
            part_2(
                "#######
#######
#######
#######
#######
#######
#######"
            ),
            196
        );
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2(&load_input("inputs/2026/day_3")), 1263);
    }
}
