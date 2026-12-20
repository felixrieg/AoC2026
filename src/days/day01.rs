use std::{collections::HashMap, time::Instant};

use crate::{
    days::day01::OPERATION::{Max, Min},
    utils,
};

const DAY: u8 = 1;

pub fn solve() {
    let input = utils::read_numbers(DAY, true);

    let start = Instant::now();
    let part1 = solve_part1(&input);
    let duration1 = start.elapsed();

    let start = Instant::now();
    let part2 = solve_part2(&input);
    let duration2 = start.elapsed();
    utils::print_grid(DAY, part1 as usize, part2 as usize, duration1, duration2);
}

enum OPERATION {
    Min,
    Max,
}

fn solve_part1(input: &[i64]) -> i64 {
    let mut counts: HashMap<i64, i32> = HashMap::new();

    for id in input {
        let count = counts.get(id).unwrap_or(&0);
        counts.insert(*id, count + 1);
    }

    let first = get_and_remove(&mut counts, Max);
    let second = get_and_remove(&mut counts, Max);
    let third = get_and_remove(&mut counts, Max);

    return first * second * third;
}

fn solve_part2(input: &[i64]) -> i64 {
    let mut counts: HashMap<i64, i32> = HashMap::new();

    for id in input {
        let count = counts.get(id).unwrap_or(&0);
        counts.insert(*id, count + 1);
    }

    let first = get_and_remove(&mut counts, Min);
    let second = get_and_remove(&mut counts, Min);
    let third = get_and_remove(&mut counts, Min);

    return first * second * third;
}

fn get_and_remove(counts: &mut HashMap<i64, i32>, operation: OPERATION) -> i64 {
    let id = match operation {
        OPERATION::Min => *counts
            .iter()
            .min_by(|a, b| a.1.cmp(&b.1))
            .map(|(k, _v)| k)
            .unwrap(),
        OPERATION::Max => *counts
            .iter()
            .max_by(|a, b| a.1.cmp(&b.1))
            .map(|(k, _v)| k)
            .unwrap(),
    };
    counts.remove_entry(&id);
    id
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore]
    fn example_part_1() {
        let input = utils::read_numbers(DAY, true);

        let result = solve_part1(&input);
        assert_eq!(result, 186276);
    }

    #[test]
    #[ignore]
    fn solve_part_1() {
        let input_lines = utils::read_numbers(DAY, false);

        let part1 = solve_part1(&input_lines);
        assert_eq!(part1, 145344468);
    }

    #[test]
    #[ignore]
    fn example_part_2() {
        let input = utils::read_numbers(DAY, true);
        let result = solve_part2(&input);
        assert_eq!(result, 193050);
    }

    #[test]
    #[ignore]
    fn solve_part_2() {
        let input_lines = utils::read_numbers(DAY, false);

        let part2 = solve_part2(&input_lines);
        assert_eq!(part2, 11290448);
    }
}
