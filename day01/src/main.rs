//! Advent of Code 2026 – Day 01
//! https://adventofcode.com/2026/day/1

use std::{fs, str::Lines};

fn get_list(lines: Lines<'_>) -> Vec<usize> {
    let mut counts = vec![0usize; 1000];

    for part in lines {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let value: usize = part.parse().expect("invalid input");
        counts[value] += 1;
    }
    
    return counts;
}

// Rename `_input` to `input` once you start using it.
fn part1(input: &str) -> u64 {
    let parts = input.lines();

    let mut pairs: Vec<(usize, usize)> = get_list(parts).iter().copied().enumerate().collect();
     // pair is now (value, count), sort by count ascending
    pairs.sort_by(|a, b| b.1.cmp(&a.1));

    let mtotal = pairs[0].0 * pairs[1].0 * pairs[2].0;
    return mtotal as u64;
}

fn part2(input: &str) -> u64 {
    let parts = input.lines();

    let mut pairs: Vec<(usize, usize)> = get_list(parts).iter().copied().enumerate().filter(|(_, count)| *count > 0).collect();
    // pair is now (value, count), sort by count descending
    pairs.sort_by(|a, b| a.1.cmp(&b.1));

    let mtotal = pairs[0].0 * pairs[1].0 * pairs[2].0;
    return mtotal as u64;
}

fn main() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");
    let input = fs::read_to_string(path).expect("input.txt missing - run `./aoc fetch 01` or paste it in");

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    // Paste the example from the puzzle text here.
    const EXAMPLE: &str = "57
                            57
                            55
                            57
                            76
                            78
                            57
                            45
                            43
                            78
                            43
                            76
                            43
                            78
                            57
                            45
                            57
                            76
                            43
                            43
                            76
                        ";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
