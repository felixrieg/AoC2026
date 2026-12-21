use std::time::Instant;

use crate::utils;

const DAY: u8 = 4;

pub fn solve() {
    let inputs = utils::read_lines(DAY, false);

    let start = Instant::now();
    let part1 = solve_part1(&inputs);
    let duration1 = start.elapsed();

    let start = Instant::now();
    let part2 = solve_part2(&inputs);
    let duration2 = start.elapsed();

    utils::print_grid(DAY, part1, part2, duration1, duration2);
}

fn solve_part1(input: &[String]) -> usize {
    input.into_iter().map(|row| find_smallest_code(row)).sum()
}

fn solve_part2(input: &[String]) -> usize {
    0
}


fn find_smallest_code(barcode: &str) -> usize {
    let mut codes = vec![];

    for i in 0 .. barcode.len() {

        if barcode.chars().nth(i) != Some('?') {
            add_to_codes(&mut codes, vec![barcode.chars().nth(i).unwrap()]);
        } else {
            add_to_codes(&mut codes, vec!['r', 'g', 'b', 'o', 'y', 'v']);
        }
        

        if codes.iter().any(|code| is_code_valid_for(code, barcode)) {
            return i + 1;
        }

    }


    0
}

fn add_to_codes(codes: &mut Vec<String>, ch: Vec<char>) {
    if codes.len() == 0 {
        codes.append(&mut ch.iter().map(|c| c.to_string()).collect());
        return;
    }
    for _ in 0..codes.len() {
        
        if let Some(code) = codes.pop() {
            for &c in &ch {
                let mut new_code = code.clone();
                new_code.push(c);
                codes.insert(0, new_code);
            }
        }

    }
}

fn is_code_valid_for(code: &str, barcode: &str) -> bool {
    if code.is_empty() || barcode.is_empty() {
        return false;
    }

    assert!(!code.contains("?"));

    for i in 0..barcode.len() {

        if barcode.chars().nth(i) == Some('?') {
            continue;
        }

        if barcode.chars().nth(i) != code.chars().nth(i % code.len()) {
            return false;
        }
    }
    true
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore]
    fn example_part_1() {
        let input = utils::read_lines(DAY, true);

        let result = solve_part1(&input);
        assert_eq!(result, 16);
    }

    #[test]
    #[ignore]
    fn solve_part_1() {
        let input = utils::read_lines(DAY, false);

        let part1 = solve_part1(&input);
        assert_eq!(part1, 7954);
    }

    #[test]
    #[ignore]
    fn example_part_2() {
        let input = utils::read_lines(DAY, true);
        let result = solve_part2(&input);
        assert_eq!(result, 0);
    }

    #[test]
    #[ignore]
    fn solve_part_2() {
        let input = utils::read_lines(DAY, false);

        let part2 = solve_part2(&input);
        assert_eq!(part2, 0);
    }
}
