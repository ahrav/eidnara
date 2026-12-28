#!/bin/bash
# counts.sh DB: one line a table of the SQLite file DB (opened read-only, immutable): rows, and a hash of its rows in rowid order
db=$1
for t in $(sqlite3 "file:$db?immutable=1" "select name from sqlite_master where type='table' and name not like 'sqlite_%' order by name"); do
  n=$(sqlite3 "file:$db?immutable=1" "select count(*) from \"$t\"")
  h=$(sqlite3 "file:$db?immutable=1" "select * from \"$t\" order by 1,2" 2>/dev/null | sha256sum | cut -c1-16)
  echo "$t $n $h"
done
