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

fn part2(_input: &str) -> u64 {
    todo!("part 2")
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

    #[test]
    #[ignore = "fill in EXAMPLE and the expected answer first"]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE1), 0);
    }
}
