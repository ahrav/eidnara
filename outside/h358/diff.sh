#!/bin/sh
# Outside seat h358: lays the answers of two runs side by side. Usage: diff.sh <outside_h358 test binary> <runs dir> <first> <second>
set -eu
H358_A="$2/$3.answers.jsonl" H358_B="$2/$4.answers.jsonl" "$1" h358_diff --exact --nocapture 2>&1 |
  grep -v -e '^running' -e '^test ' -e '^$' | sed "s|$2/||g"
