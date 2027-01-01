#!/usr/bin/env bash
# seat h515: rowcount.sh <tag>: the rows of every table of the two SQLite files under the data root of ROOT, one line a table, into $S/rows-<tag>.txt
. /data/tsw/tmp/h515.PBlvGe/env.sh
out="$S/rows-$1.txt"; : > "$out"
for db in eidnara/context/kernel/kernel.sqlite eidnara/context/store.db; do
  f="$XDG_DATA_HOME/$db"
  for t in $(sqlite3 -readonly "$f" "select name from sqlite_master where type='table' and name not like 'sqlite_%' order by name"); do
    printf '%s %s %s\n' "$(basename $db)" "$t" "$(sqlite3 -readonly "$f" "select count(*) from \"$t\"")" >> "$out"
  done
done
wc -l < "$out"
