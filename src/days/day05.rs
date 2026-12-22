use std::{collections::HashSet, time::Instant};

use crate::{days::day05::Command::Value, utils};

const DAY: u8 = 5;

pub fn solve() {
    let inputs = utils::read_input(DAY, false);

    let start = Instant::now();
    let part1 = solve_part1(&inputs);
    let duration1 = start.elapsed();

    let start = Instant::now();
    let part2 = solve_part2(&inputs);
    let duration2 = start.elapsed();

    utils::print_grid(DAY, part1, part2, duration1, duration2);
}

fn solve_part1(input: &String) -> usize {
    let possible_commands = parse_commands(input);


    let mut solutions: HashSet<usize> = HashSet::new();
    solutions.insert(0);

    for _ in 0..3 {
        let mut new_solutions : HashSet<usize> = HashSet::new();
        for &current_value in &solutions {
            for command in &possible_commands {
                let mut new_value = current_value;
                execute_command(&mut new_value, command);
                new_solutions.insert(new_value);
            }
        }
        solutions = [solutions, new_solutions].into_iter().flatten().collect();
    }

    solutions.iter().sum()
}

fn solve_part2(input: &String) -> usize {
    let possible_commands = parse_commands(input);

    let mut solutions: HashSet<usize> = HashSet::new();
    solutions.insert(0);

    let mut added_no_solution = false;

    while !added_no_solution {
        let mut new_solutions : HashSet<usize> = HashSet::new();
        let mut added_solution = false;
        for &current_value in &solutions {
            for command in &possible_commands {
                let mut new_value = current_value;
                execute_command(&mut new_value, command);
                if new_value < 10000 && !solutions.contains(&new_value){
                    new_solutions.insert(new_value);
                    added_solution = true;
                }
            }
        }
        solutions = [solutions, new_solutions].into_iter().flatten().collect();
        if !added_solution {
            added_no_solution = true;
        }
    }

    solutions.iter().sum()
}

#[derive(Debug)]
enum Command {
    Value(usize),
    Multiply(usize),
    Divide(usize),
    Replace((usize, usize)),
    Oct,
    Backspace
}

fn execute_command(current_value: &mut usize, command: &Command) {
    match command {
        Command::Value(value) => {
            *current_value *= 10;
            *current_value += value;
        }
        Command::Multiply(value) => {
            *current_value *= value;
        }
        Command::Divide(value) => {
            *current_value /= value;
        }
        Command::Replace((from, to)) => {
            *current_value = current_value.to_string().replace(&from.to_string(), &to.to_string()).parse::<usize>().unwrap_or(*current_value);
        }
        Command::Oct => {
            // Convert the current value to octal representation
            *current_value = format!("{:o}", *current_value).parse::<usize>().unwrap_or(*current_value);
        }
        Command::Backspace => {
            *current_value /= 10;
        }
    }

}

fn parse_commands(input: &String) -> Vec<Command> {
    input.split("[")
        .map(|x| x.trim())
        .filter(|x| x.len() >= 2)
        .map(|x| x.strip_suffix(|_: char| true).unwrap_or(x))
        .filter_map(|x| parse_command(x))
        .collect()
}

fn parse_command(command: &str) -> Option<Command> {
    if let Ok(value) = command.parse::<usize>() {
        return Some(Value(value))
    }

    if command == "oct" {
        return Some(Command::Oct);
    }

    if command == "bksp" {
        return Some(Command::Backspace);
    }

    if command.starts_with("*") {
        if let Ok(value) = command[1..].parse::<usize>() {
            return Some(Command::Multiply(value));
        }
    }

    if command.starts_with("/") {
        if let Ok(value) = command[1..].parse::<usize>() {
            return Some(Command::Divide(value));
        }
    }

    if command.contains("->") {
        let parts: Vec<&str> = command.split("->").collect();
        if parts.len() == 2 {
            if let (Ok(from), Ok(to)) = (parts[0].trim().parse::<usize>(), parts[1].trim().parse::<usize>()) {
                return Some(Command::Replace((from, to)));
            }
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore]
    fn example_part_1() {
        let input = utils::read_input(DAY, true);

        let result = solve_part1(&input);
        assert_eq!(result, 4268);
    }

    #[test]
    #[ignore]
    fn solve_part_1() {
        let input = utils::read_input(DAY, false);

        let part1 = solve_part1(&input);
        assert_eq!(part1, 26902);
    }

    #[test]
    #[ignore]
    fn example_part_2() {
        let input = utils::read_input(DAY, true);
        
        let result = solve_part2(&input);
        assert_eq!(result, 35332647);
    }

    #[test]
    #[ignore]
    fn solve_part_2() {
        let input = utils::read_input(DAY, false);

        let part2 = solve_part2(&input);
        assert_eq!(part2, 42615836);
    }
}
