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
    input.into_iter().map(|row| find_smallest_code_for(row)).sum()
}

fn solve_part2(input: &[String]) -> usize {
    let combined_input: String = input.join("");
    find_smallest_code_for(&combined_input)
}

fn find_smallest_code_for(barcode: &str) -> usize {
    let bytes = barcode.as_bytes();
    let mut template = vec![0u8; bytes.len()];
    'outer: for length in 1..=bytes.len() {
        template[..length].fill(b'?');
        let mut slot = 0;
        for &b in bytes {
            if b != b'?' {
                let t = &mut template[slot];
                if *t == b'?' {
                    *t = b;
                } else if *t != b {
                    continue 'outer;
                }
            }
            slot += 1;
            if slot == length {
                slot = 0;
            }
        }
        return length;
    }
    0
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
        assert_eq!(result, 16);
    }

    #[test]
    #[ignore]
    fn solve_part_2() {
        let input = utils::read_lines(DAY, false);

        let part2 = solve_part2(&input);
        assert_eq!(part2, 1755);
    }
}
