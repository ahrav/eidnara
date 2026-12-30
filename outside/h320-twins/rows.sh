#!/bin/bash
# rows.sh <root dir>: every row of every table of the two stores that holds a mark of either twin, from a copy of the
# files (so that a running daemon's stores are read and not opened in place); one line a row, cut at 400 bytes.
set -uo pipefail
dir="$1"; tmp="$(mktemp -d "${H320_SCR:-$TMPDIR}/rows.XXXXXX")"
for db in eidnara/context/store.db eidnara/context/kernel/kernel.sqlite; do
  [ -f "$dir/$db" ] || continue
  cp "$dir/$db" "$tmp/db"; for side in -wal -shm; do [ -f "$dir/$db$side" ] && cp "$dir/$db$side" "$tmp/db$side"; done
  for t in $(sqlite3 "$tmp/db" "select name from sqlite_master where type='table' and name not like 'sqlite_%' order by name" 2>/dev/null); do
    sqlite3 "$tmp/db" "select * from \"$t\"" 2>/dev/null | grep -aE 'mirk|dovo' | cut -c1-400 | sed "s|^|$(basename "$db"):$t\t|"
  done
  rm -f "$tmp"/db*
done
rmdir "$tmp"
