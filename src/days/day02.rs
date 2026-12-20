use std::{collections::HashMap, time::Instant};

use crate::utils;

const DAY: u8 = 2;

pub fn solve() {
    let inputs = utils::read_input_and_split(DAY, false, "");

    let start = Instant::now();
    let part1 = solve_part1(&inputs);
    let duration1 = start.elapsed();

    let start = Instant::now();
    let part2 = solve_part2(&inputs);
    let duration2 = start.elapsed();
    utils::print_grid(DAY, part1 as usize, part2 as usize, duration1, duration2);
}

fn solve_part1(input: &[String]) -> usize {
    let mut count = go_from_to("r", &input[0]);
    for i in 0..(input.len() - 1) {
        count += go_from_to(&input[i], &input[i + 1]);
    }
    count
}

fn go_from_to(from: &str, to: &str) -> usize {
    if from == to {
        return 6;
    }
    (location(to) - location(from) + 6) as usize % 6
}

fn location(of: &str) -> isize {
    match of {
        "r" => 0,
        "o" => 1,
        "y" => 2,
        "g" => 3,
        "b" => 4,
        "v" => 5,
        _ => 0,
    }
}

fn solve_part2(input: &[String]) -> usize {
    let mut counts: HashMap<&str, usize> = HashMap::new();

    for id in input {
        let count = counts.get(id.as_str()).unwrap_or(&0);
        counts.insert(id.as_str(), count + 1);
    }

    let mut distance: usize = 0;
    let mut current = "r";

    while !counts.is_empty() {
        // move to same color x times
        if counts.contains_key(current) {
            distance += counts.get(current).unwrap() * 6;
            counts.remove_entry(current);
        }

        // find next color
        let next = counts
            .iter()
            .map(|(k, _)| (k, go_from_to(current, k)))
            .max_by(|a, b| a.1.cmp(&b.1))
            .map(|(k, _v)| k)
            .unwrap_or(&"");

        if next == &"" {
            continue;
        }

        // go to next color
        distance += go_from_to(current, next);
        current = next;

        let c = counts.get(current).unwrap();
        counts.insert(current, (c - 1) as usize);
    }

    distance
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore]
    fn example_part_1() {
        let input = utils::read_input_and_split(DAY, true, "");

        let result = solve_part1(&input);
        assert_eq!(result, 16);
    }

    #[test]
    #[ignore]
    fn solve_part_1() {
        let input_lines = utils::read_input_and_split(DAY, false, "");

        let part1 = solve_part1(&input_lines);
        assert_eq!(part1, 3840);
    }

    #[test]
    #[ignore]
    fn example_part_2() {
        let input = utils::read_input_and_split(DAY, true, "");
        let result = solve_part2(&input);
        assert_eq!(result, 32);
    }

    #[test]
    #[ignore]
    fn solve_part_2() {
        let input_lines = utils::read_input_and_split(DAY, false, "");

        let part2 = solve_part2(&input_lines);
        assert_eq!(part2, 6493);
    }
}
