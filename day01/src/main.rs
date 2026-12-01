//! Advent of Code 2026 – Day 01
//! https://adventofcode.com/2026/day/1

use std::fs;

// Rename `_input` to `input` once you start using it.
fn part1(_input: &str) -> u64 {
    todo!("part 1")
}

fn part2(_input: &str) -> u64 {
    todo!("part 2")
}

fn main() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");
    let input = fs::read_to_string(path).expect("input.txt missing – run `./aoc fetch 01` or paste it in");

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
    #[ignore = "fill in EXAMPLE and the expected answer first"]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
