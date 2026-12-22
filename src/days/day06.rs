use std::{cmp::{max, min}, collections::HashMap, time::Instant};

use rayon::vec;

use crate::{types::point3d, utils};

const DAY: u8 = 6;

pub fn solve() {
    let inputs = utils::read_lines(DAY, false);

    let start = Instant::now();
    let part1 = solve_part1(&inputs);
    let duration1 = start.elapsed();

    let start = Instant::now();
    let part2 = solve_part2(&inputs, [(47,30), (29,59), (56,35)], 2026);
    let duration2 = start.elapsed();

    utils::print_grid(DAY, part1, part2, duration1, duration2);
}

fn solve_part1(input: &[String]) -> usize {
    let mut index_map = generate_linked_map(input);
    println!("{:?}", index_map);

    while index_map.len() > 1 {
        remove_outmost_points(&mut index_map);
    }
    *index_map.iter().next().unwrap().0
}

fn solve_part2(input: &[String], coordinates: [(usize, usize); 3], point: usize) -> usize {
    let mut link_map: HashMap<usize, Vec<usize>> = generate_linked_map(input);

    let mut position_map: HashMap<usize, (usize, usize)> = HashMap::new();
    position_map.insert(1, coordinates[0]);
    position_map.insert(2, coordinates[1]);
    position_map.insert(3, coordinates[2]);

    assert!(link_map.contains_key(&1));
    assert!(link_map.contains_key(&2));
    assert!(link_map.contains_key(&3));

    println!("1: {:?}", link_map.get(&1));
    println!("2: {:?}", link_map.get(&2));
    println!("3: {:?}", link_map.get(&3));

    // remove_outmost_points(&mut link_map);

    let position_map = generate_position_map(link_map);

    let transformer = calculate_transformation(position_map[&1],coordinates[0], );
    println!("position of 1: {:?}", position_map[&1]);
    println!("coordinates[1]: {:?}", coordinates[0]);
    println!("transformer: {:?}", transformer);

    let point_position = position_map[&point];

    println!("point position: {:?}", point_position);

    let transformed_point_position = (
        (point_position.0 as isize + transformer.0) as usize,
        (point_position.1 as isize + transformer.1) as usize,
    );
    println!("Transformed point position: {:?}", transformed_point_position);
    0
}

fn generate_position_map( link_map: HashMap<usize, Vec<usize>>) -> HashMap<usize, (usize, usize)> {
    let mut position_map: HashMap<usize, (usize, usize)> = HashMap::new();

    let corners = get_corners(&link_map);

    // get Corners.
    let (top_left_corner, bottom_left_corner) = get_first_two_corners(&link_map);
    position_map.insert(top_left_corner, (0,0));

    println!("Top left corner: {:?}", top_left_corner);
    println!("Bottom left corner: {:?}", bottom_left_corner);

    // position_map.insert(*bottom_left_corner, (0, sqrtf64(x)));

    // set points for corner pieces.
    let mut current = *link_map.get(&top_left_corner).unwrap().iter().min_by_key(|&&point| {
            min_distance(point, bottom_left_corner, &link_map)
        })
        .unwrap();
    let mut y = 0;
    let mut x = 0;
    let mut corner = 0;
    let transformer = [(0, 1), (1, 0), (0, -1), (-1, 0)];

    while current != top_left_corner {
        x = ((x as isize) + transformer[corner].0) as usize;
        y = ((y as isize) + transformer[corner].1) as usize;
        position_map.insert(current, (x, y));


        if corners.contains(&current) {
            corner += 1;
        }

        if let Some(next) = next_corner_point(current, &link_map, &position_map) {
            current = next;
        } else {
            break;
        }
    }

    // generate queue
    let mut queue = Vec::new();
    link_map.get(&current).unwrap().iter().for_each(|&neighbor| {
        queue.push(neighbor);
    });

    while let Some(current) = queue.pop() {
        if position_map.contains_key(&current) {
            continue;
        }
        if let Some(neighbors) = link_map.get(&current) {
            let points: Vec<(usize, usize)> = neighbors.iter().filter_map(|&neighbor| {
                position_map.get(&neighbor).copied()
            }).collect::<Vec<(usize, usize)>>();

            if points.len() < 2 {
                queue.insert(0, current);
            } else {
                let taken_points = neighbors.iter().filter_map(|&neighbor| {
                    position_map.get(&neighbor).copied()
                }).collect::<Vec<(usize, usize)>>(); 
                if let Some(pos) = calculate_own_position_from_neighbors(points, &taken_points) {
                    position_map.insert(current, pos);
                    link_map.get(&current).unwrap().iter().for_each(|&neighbor| {
                        if !position_map.contains_key(&neighbor) {
                            queue.push(neighbor);
                        }
                    });

                } else {
                    queue.insert(0, current);
                }
            }
        }
    }


    println!("points with positions: {:?}", position_map.len());
    println!("total points: {:?}", link_map.len());

    println!("Current point on path from top left to bottom left: {:?}", current);
    
    

    position_map
}

fn calculate_transformation(from: (usize, usize), to: (usize, usize)) -> (isize, isize) {
    let dx = to.0 as isize - from.0 as isize;
    let dy = to.1 as isize - from.1 as isize;
    (dx, dy)
}

fn calculate_own_position_from_neighbors(points: Vec<(usize, usize)>, taken: &Vec<(usize, usize)>) -> Option<(usize, usize)> {
    if points.len() == 2 {
        let (x1, y1) = points[0];
        let (x2, y2) = points[1];

        if x1 == x2 || y1 == y2 {
            let x = if x1 == x2 { x1 } else { (x1 + x2) / 2 };
            let y = if y1 == y2 { y1 } else { (y1 + y2) / 2 };
    
            println!("Calculated Position {:?} from neighbors {:?} {:?}", (x, y), points[0], points[1]);
            return Some((x, y));
        } else if !taken.is_empty() {
            let min_x = min(x1, x2);
            let min_y = min(y1, y2);
            let combinations = vec![(min_x, min_y), (min_x, max(y1, y2)), (max(x1, x2), min_y), (max(x1, x2), max(y1, y2))];
            let only_option = combinations.iter().filter(|x| points.contains(&x) || taken.contains(&x)).collect::<Vec<_>>();
            println!("Only option from combinations: {:?} with taken: {:?}", only_option, taken);
            if only_option.len() == 1 {
                return Some(*only_option[0]);
            }

            
        }
    } else if points.len() > 2 {
        println!("XXX sCalculating own position from neighbors: {:?}", points);
        // get the mission corner of the 4.
        if let Some(pos) = calculate_own_position_from_neighbors(vec![points[0], points[1]], taken) {
            return Some(pos);
        } else {
            return calculate_own_position_from_neighbors(vec![points[0], points[2]], taken);
        }

    }
    None
}

fn next_corner_point(current: usize, link_map: &HashMap<usize, Vec<usize>>, position_map: &HashMap<usize, (usize, usize)>) -> Option<usize> {
    link_map.get(&current).unwrap().iter().filter(|next| link_map.get(next).unwrap().len() <= 3).filter(|next| !position_map.contains_key(next)).copied().next()
}

fn get_corners(link_map: &HashMap<usize, Vec<usize>>) -> Vec<usize> {
    link_map.iter()
        .filter(|(_, values)| values.len() == 2)
        .map(|(&key, _)| key)
        .collect()
}

fn get_first_two_corners(link_map: &HashMap<usize, Vec<usize>>) -> (usize, usize) {
    let corners = get_corners(&link_map);
    let corner_distance_map_to_1_2_3 = corners.iter()
        .map(|&corner| {
            let dist_to_1 = min_distance(corner, 1, &link_map);
            let dist_to_2 = min_distance(corner, 2, &link_map);
            let dist_to_3 = min_distance(corner, 3, &link_map);
            (corner, (dist_to_1, dist_to_2, dist_to_3))
        })
        .collect::<HashMap<usize, (usize, usize, usize)>>();

    let top_left_corner = corners.iter()
        .min_by_key(|&&corner| {
            let (dist_to_1, dist_to_2, _) = corner_distance_map_to_1_2_3.get(&corner).unwrap();
            if dist_to_2 == &0 || dist_to_1 == &0 {
                return usize::MAX;
            }
            dist_to_1 + dist_to_2
        })
        .unwrap();

    let bottom_left_corner = corners.iter()
        .min_by_key(|&&corner| {
            let (_, dist_to_2, _) = corner_distance_map_to_1_2_3.get(&corner).unwrap();
            println!("Checking corner: {:?}, dist_to_2: {:?}", corner, dist_to_2);
            dist_to_2
        })
        .unwrap();

    (*top_left_corner, *bottom_left_corner)
}

fn min_distance(from: usize, to: usize, link_map: &HashMap<usize, Vec<usize>>) -> usize {
    let mut visited = HashMap::new();
    let mut queue = vec![(from, 0)];
    while let Some((current, dist)) = queue.pop() {
        if current == to {
            return dist;
        }
        if visited.contains_key(&current) {
            continue;
        }
        visited.insert(current, true);
        if let Some(neighbors) = link_map.get(&current) {
            for &neighbor in neighbors {
                queue.insert(0, (neighbor, dist + 1));
            }
        }
    }
    usize::MAX

}

fn remove_outmost_points(map: &mut HashMap<usize, Vec<usize>>) {
    let keys_to_remove: Vec<usize> = map.iter()
        .filter(|(_, values)| values.len() <= 2)
        .map(|(key, _)| *key)
        .collect();

    for key in keys_to_remove {
        if let Some(values) = map.remove(&key) {
            for value in values {
                if let Some(existing_values) = map.get_mut(&value) {
                    existing_values.retain(|&v| v != key);
                }
            }
        }
    }
}

fn generate_linked_map(input: &[String]) -> HashMap<usize, Vec<usize>> {
    let mut map = HashMap::new();
    for line in input {
        let (index, values) = parse_line(line);
        if !map.contains_key(&index){
            map.insert(index, values.clone());
        } else {
            let existing_values = map.get_mut(&index).unwrap();
            existing_values.extend(values.clone());
        }

        // is a linked map, so we need to add the other way around as well
        for value in &values {
            if !map.contains_key(value) {
                map.insert(*value, vec![index]);
            } else {
                let existing_values = map.get_mut(value).unwrap();
                existing_values.push(index);
            }
        }
    }
    map
}

fn parse_line(line: &str) -> (usize, Vec<usize>) {
    // parse line A-B,C,...
    let mut parts = line.split("-");
    let index = parts.next().unwrap().parse::<usize>().unwrap();
    let values = parts.next().unwrap().split(",").map(|s| s.parse::<usize>().unwrap()).collect();
    (index, values)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore]
    fn example_part_1() {
        let input = utils::read_lines(DAY, true);

        let result = solve_part1(&input);
        assert_eq!(result, 6);
    }

    #[test]
    #[ignore]
    fn solve_part_1() {
        let input = utils::read_lines(DAY, false);

        let part1 = solve_part1(&input);
        assert_eq!(part1, 0);
    }

    #[test]
    #[ignore]
    fn example_part_2() {
        let input = utils::read_lines(DAY, true);

        let result = solve_part2(&input, [(11,20), (10,22), (12,20)],7);
        assert_eq!(result, 0);
    }

    #[test]
    #[ignore]
    fn solve_part_2() {
        let input = utils::read_lines(DAY, false);

        let part2 = solve_part2(&input, [(47,30), (29,59), (56,35)],2026);
        assert_eq!(part2, 0);
    }

    // #[test]
    // fn test_calculate_own_position_from_neighbors() {
    //     let points = [(0, 0), (1, 1)];
    //     let calculated_position = calculate_own_position_from_neighbors(vec![points[0], points[1]]);
    //     println!("Calculated position: {:?}", calculated_position);
    // }
}
