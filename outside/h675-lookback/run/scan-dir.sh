#!/bin/bash
# usage: scan-dir.sh <label> <dir>...   For every file under each directory (a file named connection*.json is left
# unread, since it holds a daemon's key): the count of each made-up word; then, for a copy of each SQLite store found,
# the rows of each table that hold it. Words: quorvintha (the typed rule), zelmuriq (its correction).
label="$1"; shift
for dir in "$@"; do
  [ -d "$dir" ] || continue
  find "$dir" -type f ! -name 'connection*.json' ! -path '*/node_modules/*' ! -path '*/generations/*' ! -name '*.node' -print0 | while IFS= read -r -d '' f; do
    a=$(grep -ao 'quorvintha' "$f" | wc -l); b=$(grep -ao 'zelmuriq' "$f" | wc -l)
    [ $((a+b)) -gt 0 ] && printf 'file\t%s\t%s\tquorvintha=%s\tzelmuriq=%s\n' "$label" "${f#$dir/}" "$a" "$b"
  done
  find "$dir" -type f \( -name '*.db' -o -name '*.sqlite' \) ! -path '*/node_modules/*' -print0 | while IFS= read -r -d '' db; do
    peek=$(mktemp -d "${TMPDIR:-/tmp}/h675-peek.XXXXXX") || exit 1
    cp "$db" "$peek/s.db"; [ -f "$db-wal" ] && cp "$db-wal" "$peek/s.db-wal"
    for t in $(sqlite3 "$peek/s.db" "select name from sqlite_master where type='table' and name not like 'sqlite_%'" 2>/dev/null); do
      for w in quorvintha zelmuriq; do
        n=$(sqlite3 "$peek/s.db" ".mode list" "select * from \"$t\"" 2>/dev/null | grep -ac "$w")
        [ "$n" != "0" ] && printf 'table\t%s\t%s\t%s\t%s rows hold %s\n' "$label" "${db#$dir/}" "$t" "$n" "$w"
      done
    done
    rm -r "${peek:?}"
  done
done
