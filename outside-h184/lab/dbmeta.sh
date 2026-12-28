#!/bin/bash
# dbmeta.sh DB: the header fields and markers of one SQLite file (a scratch copy)
db=$1
for p in user_version application_id page_size page_count freelist_count journal_mode schema_version; do echo "$p=$(sqlite3 "$db" "pragma $p")"; done
sqlite3 "$db" "select 'schema objects='||count(*) from sqlite_master"
sqlite3 "$db" "select 'schema sha256='||hex(sha3(group_concat(sql,char(10)))) from (select sql from sqlite_master order by name)" 2>/dev/null
sqlite3 "$db" "select type||' '||name from sqlite_master order by 1,2" | sha256sum | cut -c1-16
