#!/bin/bash
# group.sh <table file> <regex of record ids>: the records of the table whose id matches, in the table's order.
awk -v re="$2" '/^[A-Za-z]/ { split($0, a, " \\| "); on = (a[1] ~ re) } on' "$1"
