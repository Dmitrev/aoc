use std::{cmp::Reverse, collections::HashMap, fs};

fn main() {
    let input = fs::read_to_string("input/day01.txt").unwrap();

    let counted = count_numbers(&input);

    println!("Part 1 answer: {}", part1(&counted));
    println!("Part 2 answer: {}", part2(&counted));
}


fn part1(counted: &[(usize, usize)]) -> usize {
    let mut entries = counted.to_vec();
    entries.sort_by_key(|&(num, count)| Reverse((count, num)));
    multiply_top3(entries)
}

fn part2(counted: &[(usize, usize)]) -> usize {
    let mut entries = counted.to_vec();
    entries.sort_by_key(|&(num, count)| (count, num));
    multiply_top3(entries)
}

fn multiply_top3(entries: Vec<(usize, usize)>) -> usize {
    entries
        .iter()
        .take(3)
        .map(|&(num, _)| num)
        .product()
}

fn count_numbers(input: &str) -> Vec<(usize, usize)> {
    let mut map: HashMap<usize, usize> = HashMap::new();

    for number in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        *map.entry(number.parse().unwrap()).or_insert(0) += 1;
    }

    map.into_iter().collect()
}
