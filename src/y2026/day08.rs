fn parse_input(input: &str) -> (&str, usize, usize) {
    let (mut seed, mut start_index, mut length) = ("", 0, 0);
    for l in input.lines() {
        if let Some(s) = l.strip_prefix("Seed: ") {
            seed = s;
        } else if let Some(s) = l.strip_prefix("Password start: ") {
            start_index = s.parse().unwrap();
        } else if let Some(s) = l.strip_prefix("Password length: ") {
            length = s.parse().unwrap();
        } else {
            panic!("Cannot parse line: '{}'", l);
        }
    }
    (seed, start_index, length)
}

// What is the password after expanding the seed to the required length?
pub fn part_1(input: &str) -> String {
    let (seed, start_index, length) = parse_input(input);

    // Simple brute force approach by extending seed each step
    let mut result = seed.to_string();
    let mut step = 0;

    while result.len() < start_index + length {
        step += 1;
        // Each step N adds the last N characters in reverse
        let next_part: String = result[step - 1..step - 1 + step].chars().rev().collect();
        result.push_str(&next_part);
    }

    result[start_index - 1..start_index - 1 + length].to_string()
}

// Same as part 1, but increment start by 100 000 000 000 000
pub fn part_2(input: &str) -> String {
    let (seed, start_index, length) = parse_input(input);
    let seed: Vec<char> = seed.chars().collect();
    let l = seed.len();
    let start_index = start_index + 100000000000000;
    let mut result: Vec<char> = Vec::with_capacity(length);

    // Each expansion of the seed adds n characters at step n
    // Can resolve backwards from each target index i to the original seed
    // Size S of string after n steps: S = l + n(n+1)/2
    //                                 0 = n^2 + n - 2 * (S - l)
    // For a x^2 + b x + c = 0
    // Quadratic formula: x = (-b +- sqrt(b^2 - 4 a c)) / 2 a
    //
    // So n = (-1 + sqrt(-1^2 + 4*1*2*(S - l))) / 2*a
    //    n = (-1 + sqrt(1 + 8*(S - l)) / 2
    // String must reach length start_index + length.
    // For the example problem use S = 100000000000068 -> n = 14 142 136

    // At step n, the indices are at start_index + offset(one of 0..length)
    // In step n - 1, they are in S_n-1[n-1..n-1+length], reversed -> need to calculate offset
    // Then calculate new n required to reach that position and repeat until i < l

    for i_offset in 0..length {
        let mut i = start_index + i_offset - 1;
        while i >= l {
            // Jump to step required to reach index i
            let n = ((1 + 8 * (i - l)).isqrt() - 1) / 2 + 1;
            // Size of string at step n-1
            let s_prev = l + (n - 1) * n / 2;
            // i is at s_prev + offset
            let offset = i - s_prev;
            // println!("{} {} {} {}", i, n, s_prev, offset);

            // Use offset to find i in the previous step
            i = (n - 1) + (n - 1) - offset;
        }
        result.push(seed[i]);
        // println!("{:?}", result);
    }

    result.iter().collect()
}

#[cfg(test)]
mod tests {
    use crate::util::util::load_input;

    use super::*;

    const EXAMPLE_INPUT_1: &str = "Seed: abcde
Password start: 60
Password length: 8";

    #[test]
    fn test_part_1_example() {
        assert_eq!(part_1(EXAMPLE_INPUT_1), "dceacbed");
    }

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(&load_input("inputs/2026/day_8")), "gvhjrvqpmrhjqpmg");
    }

    #[test]
    fn test_part_2_example() {
        assert_eq!(part_2(EXAMPLE_INPUT_1), "edebcaac");
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2(&load_input("inputs/2026/day_8")), "qvrmgjqpmgvhjqpr");
    }
}
