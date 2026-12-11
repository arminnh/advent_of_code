use std::{
    collections::{HashMap, HashSet},
    dbg,
    str::FromStr,
    vec,
};

#[derive(Clone, Debug)]
enum Button {
    Num(usize),
    Mul(usize),
    Div(usize),
    Replace(usize, usize),
    Octal(),
    Backspace(),
}

impl FromStr for Button {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s
            .strip_prefix("[")
            .ok_or("no prefix")?
            .strip_suffix("]")
            .ok_or("no suffix")?;

        if s == "oct" {
            Ok(Button::Octal())
        } else if s == "bksp" {
            Ok(Button::Backspace())
        } else if let Some(num_str) = s.strip_prefix('*') {
            let num = num_str.parse::<usize>().map_err(|e| e.to_string())?;
            Ok(Button::Mul(num))
        } else if let Some(num_str) = s.strip_prefix('/') {
            let num = num_str.parse::<usize>().map_err(|e| e.to_string())?;
            Ok(Button::Div(num))
        } else if let Some((from_str, to_str)) = s.split_once("->") {
            let from = from_str.parse::<usize>().map_err(|e| e.to_string())?;
            let to = to_str.parse::<usize>().map_err(|e| e.to_string())?;
            Ok(Button::Replace(from, to))
        } else {
            let num = s.parse::<usize>().map_err(|e| e.to_string())?;
            Ok(Button::Num(num))
        }
    }
}

impl Button {
    fn press(&self, x: usize) -> usize {
        match self {
            Button::Num(num) => x * 10 + num,
            Button::Mul(num) => x * num,
            Button::Div(num) => x / num,
            Button::Replace(from, to) => x
                .to_string()
                .replace(&from.to_string(), &to.to_string())
                .parse()
                .unwrap(),
            Button::Octal() => to_octal(x),
            Button::Backspace() => x / 10,
        }
    }
}

fn to_octal(mut x: usize) -> usize {
    let mut out = 0;
    let mut i = 0;
    while x > 0 {
        let next_digit = x % 8;
        out += next_digit * 10_usize.pow(i);
        x /= 8;
        i += 1;
    }
    out
}

fn parse_input(input: &str) -> Vec<Button> {
    let buttons: Vec<Button> = input
        .split_whitespace()
        .map(|s| Button::from_str(s).unwrap())
        .collect();
    buttons
}

// What is the sum of every number reachable in at most three button presses?
pub fn part_1(input: &str) -> usize {
    let buttons = parse_input(input);

    let mut frontier: Vec<(usize, usize)> = vec![(0, 0)];
    let mut seen: HashSet<usize> = HashSet::new();

    while let Some((num, nr_buttons_pressed)) = frontier.pop() {
        seen.insert(num);
        if nr_buttons_pressed < 3 {
            for b in &buttons {
                let next_num = b.press(num);
                frontier.push((next_num, nr_buttons_pressed + 1));
            }
        }
    }

    seen.iter().sum()
}

// What is the sum of every number (at most 4 digits) reachable in any number of button presses?
pub fn part_2(input: &str) -> usize {
    let buttons = parse_input(input);

    let mut frontier: Vec<usize> = vec![0];
    let mut seen: [usize; 10000] = [0; 10000];

    while let Some(num) = frontier.pop() {
        if seen[num] == 1 {
            continue;
        }
        seen[num] = 1;

        for b in &buttons {
            let next_num = b.press(num);
            if next_num <= 9999 {
                frontier.push(next_num);
            }
        }
    }

    seen.iter()
        .enumerate()
        .skip(1)
        .filter(|(_, x)| **x == 1)
        .map(|(i, _)| i)
        .sum()
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

    use crate::util::util::load_input;

    use super::*;

    const EXAMPLE_INPUT_1: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_to_octal() {
        assert_eq!(to_octal(8), 10);
        assert_eq!(to_octal(9), 11);
        assert_eq!(to_octal(10), 12);
        assert_eq!(to_octal(16), 20);
        assert_eq!(to_octal(17), 21);
    }

    #[test]
    fn test_part_1_example() {
        assert_eq!(part_1(EXAMPLE_INPUT_1), 4268);
    }

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(&load_input("inputs/2026/day_5")), 23055);
    }

    #[test]
    fn test_part_2_example() {
        assert_eq!(part_2(EXAMPLE_INPUT_1), 35332647);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2(&load_input("inputs/2026/day_5")), 38595490);
    }
}
