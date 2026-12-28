#!/bin/bash
# wordcount.sh ROOT WORD...: for each WORD, the files under ROOT/eidnara that hold it (raw bytes), with the count of
# its occurrences, and for the two stores the tables whose rows hold it, with the count of such rows.
root=$1; shift
for word in "$@"; do
  echo "## $word: files under eidnara/ (occurrences)"
  grep -r -a -o -F "$word" "$root/eidnara" 2>/dev/null | cut -d: -f1 | sed "s|$root/eidnara/||; s|artifacts/objects/.*|artifacts/objects/*|; s|lifecycle/generations/.*|lifecycle/generations/*|" | sort | uniq -c | awk '{print "  " $2 " " $1}'
  for db in context/store.db context/kernel/kernel.sqlite; do
    cp "$root/eidnara/$db" "$root.wc.db"; [ -f "$root/eidnara/$db-wal" ] && cp "$root/eidnara/$db-wal" "$root.wc.db-wal"
    for t in $(sqlite3 "$root.wc.db" "select name from sqlite_master where type='table' and name not like 'sqlite_%' order by name"); do
      n=$(sqlite3 "$root.wc.db" "select * from \"$t\"" 2>/dev/null | grep -a -c -F "$word")
      [ "$n" != 0 ] && echo "  table $(basename $db):$t rows $n"
    done
    rm -f "$root.wc.db" "$root.wc.db-wal" "$root.wc.db-shm"
  done
done
