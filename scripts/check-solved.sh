#!/usr/bin/env bash
# Runs at 02:00 (systemd user timer). Warns if yesterday's puzzle is not marked solved.
set -euo pipefail
REPO="$(dirname "$(readlink -f "$0")")/.."

# At 02:00 on Dec N+1 we check day N.
month=$(date -d yesterday +%m); day=$(date -d yesterday +%d)
[[ $month == 12 && 10#$day -le 12 ]] || exit 0

if [[ ! -f "$REPO/day$day/.solved" ]]; then
  notify-send -u critical -a "Advent of Code" \
    "🎄 AoC Day $((10#$day)) not solved yet" \
    "Day $((10#$day)) isn't marked solved. Run ./aoc solved $day once you have both stars."
fi
