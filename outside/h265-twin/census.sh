#!/bin/bash
# census.sh <snapshot dir>: the census of a stopped data root that stands as <snapshot dir>/root.
#   files.tsv  one line a file: sha256, bytes, path
#   rows/<store>/<table>.rows  one line a row, every column as SQLite quotes it, line ends written \n, sorted
#   counts.tsv one line a table: store, table, rows
set -euo pipefail
snap="$1"
cd "$snap/root"
find . -type f -print0 | sort -z | xargs -0 sha256sum | while read -r sum path; do printf '%s\t%s\t%s\n' "$sum" "$(stat -c %s "$path")" "$path"; done > "$snap/files.tsv"
tmp="$(mktemp -d "${TMPDIR:-/tmp}/census.XXXXXX")"
rm -rf "$snap/rows"; : > "$snap/counts.tsv"
for store in kernel store; do
  if [ "$store" = kernel ]; then db=eidnara/context/kernel/kernel.sqlite; else db=eidnara/context/store.db; fi
  [ -f "$db" ] || continue
  # a copy is read, so that the snapshot's own files keep the bytes the stopped daemon left
  cp "$db" "$tmp/$store.db"; for side in -wal -shm; do [ -f "$db$side" ] && cp "$db$side" "$tmp/$store.db$side"; done
  mkdir -p "$snap/rows/$store"
  for table in $(sqlite3 "$tmp/$store.db" "select name from sqlite_master where type='table' and name not like 'sqlite_%' order by name"); do
    cols="$(sqlite3 "$tmp/$store.db" "select group_concat('replace(replace(quote(\"' || name || '\"), char(10), ''\\n''), char(13), ''\\r'')', ' || '','' || ') from pragma_table_info('$table')")"
    sqlite3 "$tmp/$store.db" "select $cols from \"$table\"" | LC_ALL=C sort > "$snap/rows/$store/$table.rows"
    printf '%s\t%s\t%s\n' "$store" "$table" "$(wc -l < "$snap/rows/$store/$table.rows")" >> "$snap/counts.tsv"
  done
done
# the search projection, where one stands: every table of the family that serves, search-families/<generation>/search/search.sqlite
for sdb in search-families/*/search/search.sqlite; do
  [ -f "$sdb" ] || continue
  cp "$sdb" "$tmp/search.db"; for side in -wal -shm; do [ -f "$sdb$side" ] && cp "$sdb$side" "$tmp/search.db$side"; done
  mkdir -p "$snap/rows/search"
  for table in $(sqlite3 "$tmp/search.db" "select name from sqlite_master where type='table' and name not like 'sqlite_%' and name not like '%_data' and name not like '%_idx' and name not like '%_docsize' and name not like '%_config' and name not like '%_content' order by name" 2>/dev/null); do
    cols="$(sqlite3 "$tmp/search.db" "select group_concat('replace(replace(quote(\"' || name || '\"), char(10), ''\\n''), char(13), ''\\r'')', ' || '','' || ') from pragma_table_info('$table')")"
    sqlite3 "$tmp/search.db" "select $cols from \"$table\"" 2>/dev/null | LC_ALL=C sort >> "$snap/rows/search/$table.rows"
    printf '%s\t%s\t%s\n' search "$table" "$(wc -l < "$snap/rows/search/$table.rows")" >> "$snap/counts.tsv"
  done
  rm -f "$tmp"/search.db*
done
rm -rf "$tmp"
echo "$(basename "$snap"): $(wc -l < "$snap/files.tsv") files, $(awk -F'\t' '{n+=$3} END {print n}' "$snap/counts.tsv") rows"
