#!/bin/bash
# usage: tables.sh <root> <word>   For a copy of each store of a data root (file, write-ahead log), the count of rows
# of each table whose dump holds the word; the stores are copied first and opened read-only.
R=${H675_ROOM:-/data/tsw/tmp/h675.WQO2Vu}
root="$1"; word="$2"
peek=$(mktemp -d "$R/peek.XXXXXX") || exit 1
for pair in "context/store.db:memory-store" "context/kernel/kernel.sqlite:kernel"; do
  src="$R/$root/data/eidnara/${pair%%:*}"; name="${pair##*:}"
  [ -f "$src" ] || continue
  cp "$src" "$peek/$name.db"; [ -f "$src-wal" ] && cp "$src-wal" "$peek/$name.db-wal"
  for t in $(sqlite3 -readonly "$peek/$name.db" "select name from sqlite_master where type='table' and name not like 'sqlite_%'"); do
    n=$(sqlite3 -readonly "$peek/$name.db" ".mode list" "select * from \"$t\"" 2>/dev/null | grep -ac "$word")
    [ "$n" != "0" ] && printf '%s\t%s\t%s\t%s rows hold %s\n' "$root" "$name" "$t" "$n" "$word"
  done
done
rm -r "${peek:?}"
