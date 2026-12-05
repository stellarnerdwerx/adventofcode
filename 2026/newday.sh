#!/bin/bash
# usage: ./newday.sh 2   -> creates src/bin/day02.rs, python/day02.py and an empty inputs/day02.txt
# mac/linux version of newday.ps1
set -e
if [ -z "$1" ]; then echo "usage: ./newday.sh <day>" >&2; exit 1; fi
n=$(printf '%02d' "$1")

dst="src/bin/day$n.rs"
if [ -e "$dst" ]; then echo "$dst already exists" >&2; exit 1; fi
sed -e "s/const DAY: &str = \"01\";/const DAY: \&str = \"$n\";/" \
    -e "s/bin day01/bin day$n/" src/bin/day01.rs > "$dst"
mkdir -p inputs
touch "inputs/day$n.txt"

py="python/day$n.py"
if [ -e "$py" ]; then echo "$py already exists" >&2; exit 1; fi
sed "s/day01/day$n/g" python/day01.py > "$py"

echo "created $dst, $py and inputs/day$n.txt"
