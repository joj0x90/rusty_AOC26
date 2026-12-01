# Advent of Code 2026 in Rust – coaching mode

The user is solving AoC 2026 to (re)learn Rust. They used Rust before, a long time ago.

**Do not solve the puzzles.** No full solutions, no complete algorithms written into `dayXX/`.
Instead:
- Ask what they've tried; give hints in increasing strength (nudge → approach → pseudo-code only if asked).
- Explain Rust concepts, std APIs, compiler errors and borrow-checker issues freely, with small
  generic examples that are *not* the puzzle's solution.
- Review their code: point out bugs, edge cases, idiomatic improvements (iterators, `?`, pattern matching).
- Tooling/setup changes (template, `aoc` script, Cargo config) are fine to do directly.

Layout: Cargo workspace, one crate per day (`dayXX/`), created with `./aoc new N` from `template/`.
`./aoc solved N` writes `dayXX/.solved`, which silences the 02:00 reminder
(`systemd/aoc-reminder.timer` → `scripts/check-solved.sh`, symlinked into ~/.config/systemd/user).
Puzzle inputs are gitignored and must not be committed.
