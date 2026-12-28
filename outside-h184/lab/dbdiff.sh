#!/bin/bash
# dbdiff.sh A.db B.db: one line a table: rows in A, rows in B, rows of A not in B, rows of B not in A (whole rows compared).
# Both files are scratch copies; sqlite3 opens them as they are (their logs are read).
a=$1; b=$2
for t in $(sqlite3 "$a" "select name from sqlite_master where type='table' and name not like 'sqlite_%' order by name"; sqlite3 "$b" "select name from sqlite_master where type='table' and name not like 'sqlite_%' order by name"); do echo "$t"; done | sort -u | while read -r t; do
  na=$(sqlite3 "$a" "select count(*) from \"$t\"" 2>/dev/null || echo absent)
  nb=$(sqlite3 "$b" "select count(*) from \"$t\"" 2>/dev/null || echo absent)
  if [ "$na" = absent ] || [ "$nb" = absent ]; then echo "$t $na $nb - -"; continue; fi
  if [ "$na" = 0 ] && [ "$nb" = 0 ]; then echo "$t 0 0 0 0"; continue; fi
  d=$(sqlite3 "$a" "attach '$b' as other; select (select count(*) from (select * from main.\"$t\" except select * from other.\"$t\")), (select count(*) from (select * from other.\"$t\" except select * from main.\"$t\"));" 2>&1 | tr '|' ' ')
  echo "$t $na $nb $d"
done
