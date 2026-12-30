#!/bin/sh
# poll-jobs.sh <data root> <seconds>: once a second, the embedding jobs of the newest family by state (read-only).
root=$1; n=$2; i=0
while [ $i -lt $n ]; do
  db=$(ls -t "$root"/search-families/*/search/search.sqlite 2>/dev/null | head -1)
  if [ -n "$db" ]; then
    counts=$(sqlite3 -readonly "$db" "SELECT group_concat(state||'='||c,' ') FROM (SELECT state, COUNT(*) c FROM embedding_jobs GROUP BY 1);" 2>&1 | head -1)
    echo "$(date +%s%3N) $(basename $(dirname $(dirname $db)) | cut -c1-8) $counts"
  fi
  i=$((i+1)); sleep 1
done
