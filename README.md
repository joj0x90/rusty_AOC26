# rusty_AOC26
Advent of Code 2026 in Rust

```sh
./aoc new 2        # scaffold day02/ (also fetches input if .aoc-session exists)
./aoc test 2       # run example tests
./aoc run 2        # run on your input (release build)
./aoc solved 2     # mark both stars done → no 2am reminder
./aoc status
```

Paste your puzzle input into `dayXX/input.txt` (gitignored), or put your adventofcode.com
`session` cookie into `.aoc-session` (gitignored) and use `./aoc fetch N`.

## 2am reminder
A systemd user timer runs `scripts/check-solved.sh` at 02:00 on Dec 2–13. If yesterday's
day has no `.solved` marker, you get a desktop notification.

```sh
systemctl --user list-timers aoc-reminder.timer   # check it
systemctl --user disable --now aoc-reminder.timer # turn it off
```
