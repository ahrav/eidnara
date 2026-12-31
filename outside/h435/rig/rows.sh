#!/bin/bash
# rows.sh: the rows of each table of a stopped root's Kernel store, read from the file without opening it for writing.
# usage: rows.sh <root-name>     prints "<table> <rows>" a line, then the page count, the free pages and the bytes.
S=/data/tsw/tmp/h435-fFtx8a
K="$S/$1/eidnara/context/kernel/kernel.sqlite"
db="file:$K?mode=ro&immutable=1"
for t in $(sqlite3 "$db" "select name from sqlite_master where type='table' and name not like 'sqlite_%' order by name"); do
  printf '%s %s\n' "$t" "$(sqlite3 "$db" "select count(*) from \"$t\"")"
done
printf 'page_count %s\nfreelist_count %s\nbytes %s\n' "$(sqlite3 "$db" 'pragma page_count')" "$(sqlite3 "$db" 'pragma freelist_count')" "$(stat -c %s "$K")"
