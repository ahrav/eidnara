#!/bin/bash
# poll-vectors.sh ROOT SECONDS: once a second, read-only, the selected search family's occurrences, vectors and
# embedding jobs by state under <S>/ROOT/d, one line where the reading changed.
S=/data/tsw/tmp/h268.CwYOBU
D=$S/$1/d; n=${2:-200}; last=""; t0=$(date +%s.%N)
for ((i=0; i<n; i++)); do
  p=$D/eidnara/lifecycle/search-profile.json
  if [ -f "$p" ]; then
    g=$(sed -E 's/.*"current":"([0-9a-f]+)".*/\1/' "$p")
    r=$(sqlite3 -readonly "$D/search-families/$g/search/search.sqlite" "select (select count(*) from occurrences), (select count(*) from occurrence_vectors), (select group_concat(state || '=' || n, ' ') from (select state, count(*) n from embedding_jobs group by state order by state))" 2>&1 | head -1 | cut -c1-120)
    pid=$(pgrep -n -f "direct_host_fixture" || true); cpu=""; [ -n "$pid" ] && cpu=$(awk "{printf \"%.1f\", (\$14+\$15)/100}" /proc/$pid/stat 2>/dev/null)
    line="${g:0:8} $r"; extra="daemon pid $pid cpu ${cpu}s"
  else line="no selection file"; fi
  if [ "$line" != "$last" ]; then printf "%6.1f s  %s  %s  [%s]\n" "$(echo "$(date +%s.%N) - $t0" | bc)" "$(date -u +%T)" "$line" "$extra"; last="$line"; fi
  sleep 1
done
