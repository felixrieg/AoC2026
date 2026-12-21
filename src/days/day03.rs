use std::{cmp, time::Instant};

use crate::utils;

const DAY: u8 = 3;

pub fn solve() {
    let inputs: Vec<Vec<char>> = utils::convert_to_matrix(&utils::read_lines(DAY, false));

    let start = Instant::now();
    let part1 = solve_part1(&inputs);
    let duration1 = start.elapsed();

    let start = Instant::now();
    let part2 = solve_part2(&inputs);
    let duration2 = start.elapsed();

    utils::print_grid(DAY, part1, part2, duration1, duration2);
}

fn solve_part1(input: &Vec<Vec<char>>) -> usize {
    let mut count = 0;
    for i in 0..input.len() {
        for j in 0..input[i].len() {
            if input[i][j] == '#' {
                for square_size in 1..(input.len() - i) {
                    if input[i + square_size][j] != '#' {
                        continue;
                    }
                    if input[i].len() > j + square_size  && input[i + square_size][j + square_size] == '#' && input[i][j + square_size] == '#' {
                        count += 1;
                    }
                }
            }
        }
    }

    count
}

fn solve_part2(input: &Vec<Vec<char>>) -> usize {
    let mut count = 0;
    for i in 0..input.len() {
        for j in 0..input[i].len() {
            if input[i][j] == '#' {
                for square_size in 1..=input.len() {
                    for rotation in 0..square_size {
                        if let Some(coords) = get_coordiantes(i, j, square_size, rotation, input) {
                            if coords.iter().all(|&(x, y)| input[x][y] == '#') {
                                count += 1;
                            }
                        }
                    }
                }
            }
        }
    }

    count
}

fn get_coordiantes(i: usize, j: usize, square_size: usize, rotation: usize, input: &Vec<Vec<char>>) -> Option<[(usize, usize); 4]> {
    let l: isize = (square_size as isize) - (rotation as isize);
    let r: isize = (square_size as isize) - l;
    
    let i: isize = i as isize;
    let j: isize = j as isize;

    let possible_coordiantes = [
        (i, j), 
        (i + l, j + r), 
        (i + l - r, j + r + l), 
        (i - r, j + l)
    ];

    for (x,y) in     possible_coordiantes.to_vec().into_iter(){
        if x < 0 || y < 0 {
            return None;
        }
        if x >= input.len() as isize || y >= input[i as usize].len() as isize {
            return None;
        }
    }

    possible_coordiantes.to_vec().into_iter().map(|(x,y)| (x as usize, y as usize)).collect::<Vec<(usize, usize)>>().try_into().ok()
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore]
    fn example_part_1() {
        let input = utils::convert_to_matrix(&utils::read_lines(DAY, true));
        utils::print_matrix(&input);

        let result = solve_part1(&input);
        assert_eq!(result, 91);
    }

    #[test]
    #[ignore]
    fn solve_part_1() {
        let input = utils::convert_to_matrix(&utils::read_lines(DAY, false));

        let part1 = solve_part1(&input);
        assert_eq!(part1, 309);
    }

    #[test]
    #[ignore]
    fn example_part_2() {
        let input = utils::convert_to_matrix(&utils::read_lines(DAY, true));
        let result = solve_part2(&input);
        assert_eq!(result, 196);
    }

    #[test]
    #[ignore]
    fn solve_part_2() {
        let input = utils::convert_to_matrix(&utils::read_lines(DAY, false));

        let part2 = solve_part2(&input);
        assert_eq!(part2, 1321);
    }
}
