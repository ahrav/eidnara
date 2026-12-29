#!/bin/bash
# vec.sh <root>: the live search family's embedding jobs by state and its vector count, read without writing.
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
cur="$(jq -r .current "$SCR/$1/eidnara/lifecycle/search-profile.json")"
db="$SCR/$1/search-families/$cur/search/search.sqlite"
echo "$(date -u +%H:%M:%S) gen=${cur:0:8} $(sqlite3 "file:$db?mode=ro" "select group_concat(state || '=' || n, ' ') from (select state, count(*) n from embedding_jobs group by 1)" 2>&1) vectors=$(sqlite3 "file:$db?mode=ro" "select count(*) from occurrence_vectors" 2>&1)"
