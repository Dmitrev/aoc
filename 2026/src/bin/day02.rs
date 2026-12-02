use std::{collections::HashMap, fs};

static COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn main() {
    let input = fs::read_to_string("input/day02.txt").unwrap().trim().to_string();

    println!("Part 1 answer: {}", part1(&input));
    println!("Part 2 answer: {}", part2(&input));
}


fn part1(input: &str) -> usize {

    let mut current_pos: usize = 0;
    let mut total_distance: usize = 0;

    for char in input.chars() {
        let next_pos = get_color_value(char);

        let distance;
        if next_pos > current_pos {
            distance = next_pos - current_pos; 
        } else {
            distance = COLORS.len() - (current_pos - next_pos); 
        }

        current_pos = next_pos;
        total_distance += distance;
    }

    total_distance
}

fn part2(input: &str) -> usize {
    let mut map: HashMap<char, usize> = HashMap::new();

    for char in input.chars() {
        *map.entry(char).or_insert(0) += 1;
    }

    let ideal_order = ['r', 'v', 'b', 'g', 'y', 'o'];

    let mut current_pos: usize = 0;
    let mut total_distance: usize = 0;

    for char in ideal_order {
        let count = map.entry(char).or_default().clone();
        if count == 0 {
            continue;
        }

        let next_pos = get_color_value(char);
        let distance = get_bulk_distance(current_pos, next_pos, count);

        total_distance += distance;
        current_pos = next_pos;
    }

    total_distance
}

fn get_color_value(color: char) -> usize {

    for (i, c) in COLORS.iter().enumerate() {
        if *c == color {
            return i;
        }
    }

    panic!("invalid input");
}

fn get_bulk_distance(current_pos: usize, next_pos: usize, count: usize) -> usize {
    if current_pos == next_pos {
        COLORS.len() * count
    } else if next_pos > current_pos {
        (next_pos - current_pos) + (COLORS.len() * (count - 1))
    } else {
        (COLORS.len() - (current_pos - next_pos)) + (COLORS.len() * (count - 1))
    }
}


