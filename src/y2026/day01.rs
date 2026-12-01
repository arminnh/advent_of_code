use std::collections::HashMap;

pub fn part_1(input: &str) -> usize {
    let counts = count_ids(input);

    let mut counts: Vec<(&usize, &usize)> = counts.iter().collect();
    counts.sort_by_key(|(_, counts)| *counts);

    counts.iter().rev().take(3).map(|(id, _)| *id).product()
}

fn count_ids(input: &str) -> HashMap<usize, usize> {
    let mut counts: HashMap<usize, usize> = HashMap::new();
    input.lines().for_each(|line| {
        let num = line.parse::<usize>().unwrap();
        counts.entry(num).and_modify(|c| *c += 1).or_insert(1);
    });
    counts
}

pub fn part_2(input: &str) -> usize {
    let counts = count_ids(input);

    let mut counts: Vec<(&usize, &usize)> = counts.iter().collect();
    counts.sort_by_key(|(_, counts)| *counts);

    counts.iter().take(3).map(|(id, _)| *id).product()
}

#[cfg(test)]
mod tests {
    use crate::util::util::load_input;

    use super::*;

    const EXAMPLE_INPUT_1: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn test_part_1_example() {
        assert_eq!(part_1(EXAMPLE_INPUT_1), 186276);
    }

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(&load_input("inputs/2026/day_1")), 689672100);
    }

    #[test]
    fn test_part_2_example() {
        assert_eq!(part_2(EXAMPLE_INPUT_1), 193050);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2(&load_input("inputs/2026/day_1")), 157068288);
    }
}
