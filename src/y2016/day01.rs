enum Direction {
    North = 0,
    East = 1,
    South = 2,
    West = 3,
}

impl Direction {
    fn from_index(index: usize) -> Self {
        match index % 4 {
            0 => Direction::North,
            1 => Direction::East,
            2 => Direction::South,
            3 => Direction::West,
            _ => unreachable!(),
        }
    }
    fn turn_left(self) -> Self {
        Self::from_index(self as usize + 4 - 1) // avoid subtract overflow
    }

    fn turn_right(self) -> Self {
        Self::from_index(self as usize + 1)
    }

    fn offset(self: &Self) -> (i32, i32) {
        match self {
            Direction::North => (-1, 0),
            Direction::East => (0, 1),
            Direction::South => (1, 0),
            Direction::West => (0, -1),
        }
    }
}

// How many blocks away is Easter Bunny HQ?
pub fn part_1(input: &str) -> i32 {
    input
        .lines()
        .map(|line| {
            let (final_position, _) =
                line.split(", ")
                    .fold(((0, 0), Direction::North), |((x, y), dir), instruction| {
                        let dir = if instruction.starts_with('L') {
                            dir.turn_left()
                        } else {
                            dir.turn_right()
                        };
                        let (dx, dy) = dir.offset();
                        let steps = instruction[1..]
                            .parse::<i32>()
                            .expect("Could not parse nr of steps");

                        ((x + dx * steps, y + dy * steps), dir)
                    });
            final_position.0.abs() + final_position.1.abs()
        })
        .sum()
}

pub fn part_2(input: &str) -> usize {
    0
}

#[cfg(test)]
mod tests {
    use crate::util::util::load_input;

    use super::*;

    const EXAMPLE_INPUT: &str = "R5, L5, R5, R3";

    #[test]
    fn test_part_1_example() {
        assert_eq!(part_1(EXAMPLE_INPUT), 12);
    }

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(&load_input("inputs/2016/day_1")), 146);
    }

    // #[test]
    // fn test_part_2_example() {
    //     assert_eq!(part_2(EXAMPLE_INPUT), 0);
    // }

    // #[test]
    // fn test_part_2() {
    //     assert_eq!(part_2(&load_input("inputs/2016/day_1")), 0);
    // }
}
