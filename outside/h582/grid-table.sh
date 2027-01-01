#!/bin/bash
# Outside seat h582: the grid of session q from a run's table.tsv: one line a name and a separator, with one letter a
# value in the order of mk-grid.sh's list (w written, D denied). Usage: grid-table.sh <table.tsv>
printf 'values, left to right: PORT-1234 title 48213 true none alice a1b2c3d4e5f6 prod/db/reports\n'
awk -F'\t' '$1 ~ /^q/ {split($2,a,"|"); o=($3 ~ /written/)?"w":(($3 ~ /denied/)?"D":"?"); key=a[1] "\t" a[2]; row[key]=row[key] o; if (!(key in seen)) {order[++k]=key; seen[key]=1}} END {for (i=1;i<=k;i++) print order[i] "\t" row[order[i]]}' "$1" | awk -F'\t' '{printf "%-14s [%s]\t%s\n", $1, $2, $3}'
