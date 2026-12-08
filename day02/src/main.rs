//! Advent of Code 2026 – Day 02
//! https://adventofcode.com/2026/day/2

use std::fs;

const PATTERN: &str = "roygbv";

fn part1(input: &str) -> u64 {
    let mut count: u64 = 0;
    let mut pos: u8 = 0;
    for c in input.chars() {
        if !PATTERN.contains(c) {
            panic!("invalid character: {c}");
        }
        pos = (pos + 1) % PATTERN.len() as u8;
        let mut x = PATTERN.chars().nth(pos as usize).unwrap();
        count += 1;
        while x != c {
            // wrap around if at end.
            pos = (pos + 1) % PATTERN.len() as u8;
            x = PATTERN.chars().nth(pos as usize).unwrap();
            count += 1;
        }
    }

    return count;
}

fn part2(input: &str) -> u64 {
    let mut count_r : u64 = 0;
    let mut count_o : u64 = 0;
    let mut count_y : u64 = 0;
    let mut count_g : u64 = 0;
    let mut count_b : u64 = 0;
    let mut count_v : u64 = 0;
    let mut count: u64 = 0;

    // first count the occurences of each char.
    for c in input.chars() {
        match c {
            'r' => count_r += 1,
            'o' => count_o += 1,
            'y' => count_y += 1,
            'g' => count_g += 1,
            'b' => count_b += 1,
            'v' => count_v += 1,
            _ => panic!("invalid character: {c}"),
        }
    }

    // start at input[0] and determine max distance.
    let c: char = input.chars().nth(0).unwrap();
    match c {
        'r' => count += count_r,
        'o' => count += count_o,
        'y' => count += count_y,
        'g' => count += count_g,
        'b' => count += count_b,
        'v' => count += count_v,
        _ => panic!("invalid character: {c}"),
    }

    return count;
}

fn main() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");
    let input = fs::read_to_string(path).expect("input.txt missing - run `./aoc fetch 02` or paste it in");

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    // Paste the example from the puzzle text here.
    const EXAMPLE1: &str = "roygbv";
    const EXAMPLE2: &str = "vbgyor";
    const EXAMPLE3: &str = "vvvvvv";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE1), 11);
        assert_eq!(part1(EXAMPLE2), 30);
        assert_eq!(part1(EXAMPLE3), 35);
    }

    // Paste the example from the puzzle text here.
    const EXAMPLE4: &str = "vrvbvg";
    const EXAMPLE5: &str = "groovyyoyo";
    const EXAMPLE6: &str = "roygbvroygbvroygbv";

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE4), 33);
        assert_eq!(part2(EXAMPLE5), 55);
        assert_eq!(part2(EXAMPLE6), 103);
    }
}
