#!/bin/bash
# Prints the row count of every table of the Kernel store and of the Memory Store under the data root d1.
for db in d1/eidnara/context/kernel/kernel.sqlite d1/eidnara/context/store.db; do
  for t in $(sqlite3 -readonly "/data/tsw/tmp/h588.M4aabc/$db" "SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' ORDER BY name"); do
    printf "%s %s %s\n" "$db" "$t" "$(sqlite3 -readonly "/data/tsw/tmp/h588.M4aabc/$db" "SELECT count(*) FROM \"$t\"" 2>&1 | head -1)"
  done
done
