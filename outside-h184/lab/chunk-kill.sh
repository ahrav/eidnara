#!/bin/bash
# chunk-kill.sh: the tip's deletion of an earlier release's texts, cut short. Ten rounds on a copy of the release-1
# root with 403 such rows (at <S>/q/d): the tip's eidnara-host is started, ended with SIGKILL 3 to 30 s later (3 s
# more each round), started again, left 12 s, stopped; the rows left behind the kill (from a copy of the store's
# files with its log) and behind the stop, and the stores' quick_check.
S=$(cat /home/tsw/h184-scratch-path)
L=/home/tsw/research/outside/lab
root=$S/q/d
for round in 1 2 3 4 5 6 7 8 9 10; do
  H184_BASE=chunks H184_TARGET=q "$L/restore.sh" > /dev/null
  "$L/host.sh" tip2 "$root" start+ > /dev/null
  sleep $((round * 3))
  killed=""
  for p in /proc/[0-9]*; do
    exe=$(readlink "$p/exe" 2>/dev/null) || continue
    case "$exe" in "$root/eidnara/lifecycle/generations/"*) kill -9 "${p#/proc/}" 2>/dev/null && killed="$killed ${p#/proc/}";; esac
  done
  sleep 0.3
  cp "$root/eidnara/context/store.db" "$S/q.db"; cp "$root/eidnara/context/store.db-wal" "$S/q.db-wal" 2>/dev/null
  left=$(sqlite3 "$S/q.db" 'select count(*) from chunk_transcripts'); rm -f "$S/q.db" "$S/q.db-wal" "$S/q.db-shm"
  status=$("$L/host.sh" tip2 "$root" status | sed -n 's/.*"state":"\([^"]*\)","reason":"\([^"]*\)".*/\1 \2/p')
  second=$("$L/host.sh" tip2 "$root" start+ | sed -n 's/.*"ok":\([a-z]*\),"state":"\([^"]*\)","reason":"\([^"]*\)".*/\1 \2 \3/p')
  sleep 12
  stop=$("$L/host.sh" tip2 "$root" stop | sed -n 's/.*"ok":\([a-z]*\),"state":"\([^"]*\)".*/\1 \2/p')
  echo "round $round: killed$killed at $((round * 3)) s; rows left behind the kill $left; status: $status; second start: $second; stop: $stop; rows behind the stop $(sqlite3 "$root/eidnara/context/store.db" 'select count(*) from chunk_transcripts'); quick_check $(sqlite3 "$root/eidnara/context/store.db" 'pragma quick_check') $(sqlite3 "$root/eidnara/context/kernel/kernel.sqlite" 'pragma quick_check'); history_segments $(sqlite3 "$root/eidnara/context/store.db" 'select count(*) from history_segments')"
done
