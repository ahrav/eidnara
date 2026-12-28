#!/bin/bash
# chunk-rate.sh: the tip's eidnara-host on a copy of the release-1 root that holds 403 texts beside summaries (400 of
# them made up, 16 KiB each): the count of those rows every 10 s for 150 s, read from a copy of the store's files.
S=$(cat /home/tsw/h184-scratch-path)
L=/home/tsw/research/outside/lab
H184_BASE=chunks H184_TARGET=k "$L/restore.sh"
"$L/host.sh" tip "$S/k/d" start+ > /dev/null
t0=$(date +%s)
for i in $(seq 1 15); do
  sleep 10
  cp "$S/k/d/eidnara/context/store.db" "$S/k.rate.db"; cp "$S/k/d/eidnara/context/store.db-wal" "$S/k.rate.db-wal" 2>/dev/null
  echo "$(( $(date +%s) - t0 )) s: $(sqlite3 "$S/k.rate.db" 'select count(*) from chunk_transcripts') rows, store.db-wal $(stat -c %s "$S/k/d/eidnara/context/store.db-wal" 2>/dev/null) bytes"
  rm -f "$S/k.rate.db" "$S/k.rate.db-wal" "$S/k.rate.db-shm"
done
"$L/host.sh" tip "$S/k/d" stop > /dev/null
echo "behind the stop: $(sqlite3 "$S/k/d/eidnara/context/store.db" 'select count(*) from chunk_transcripts') rows, store.db $(stat -c %s "$S/k/d/eidnara/context/store.db") bytes"
