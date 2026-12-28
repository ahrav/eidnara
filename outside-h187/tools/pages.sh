#!/bin/bash
# pages.sh DB MARKER: each raw occurrence of MARKER in the SQLite file with its page number and, by dbstat, the table
# or index that owns that page (or "free/unowned").
db=$1; m=$2
for off in $(grep -a -b -o "$m" "$db" | cut -d: -f1); do
  page=$((off / 4096 + 1))
  owner=$(bun /home/tsw/research/outside/tools/q.ts "$db" "select name, pagetype from dbstat where pageno=$page" 2>/dev/null | tr -d '\n')
  echo "offset=$off page=$page owner=${owner:-free-or-unowned}"
done
