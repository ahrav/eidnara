#!/usr/bin/env bash
# seat h458: measure.sh <root> <rounds>: the time of a bound Bind on the tip's release build and on the prototype's, turn by turn, on one data root
ROOT=$1; export ROOT; rounds=${2:-2}
. /data/tsw/tmp/h458.eGXHmV/envr.sh
B='{"bind":{"request_id":"b-1","versions":[1,2],"workspace":"'"${WS:-ws-h}"'","principal":"alice","host_session":"s-1","sources":["memory"],"operations":["find","read"]}}'
settle() { # until the daemon's own consumer has read the log, or 120 s
  for i in $(seq 1 240); do
    read -r tip cp < <(sqlite3 -readonly "$(KR)" "select (select max(commit_seq) from commit_log), (select min(checkpoint_commit_seq) from outbox_consumers);" | tr '|' ' ')
    [ "$tip" = "$cp" ] || [ $((tip - cp)) -le 1 ] && { echo "  settled: tip $tip, consumer at $cp, after $((i/2)) s"; return; }
    sleep 0.5
  done; echo "  not settled: tip $tip, consumer at $cp"; }
echo "== root $ROOT: $(sqlite3 -readonly "$(KR)" 'select count(*) from commit_log') commits"
for round in $(seq 1 "$rounds"); do
  echo "-- round $round, the tip's release build"; startr; settle
  for set in 1 2 3; do printf '  tip   '; $S/bindtime.sh "$rel/build/payload/bin/eidnara-host" 30 "$B"; done
  stopr >/dev/null
  echo "-- round $round, the prototype's release build"; startrp; settle
  printf '  proto first Bind behind the start: '; $S/bindtime.sh "$relp/build/payload/bin/eidnara-host" 1 "$B"
  for set in 1 2 3; do printf '  proto '; $S/bindtime.sh "$relp/build/payload/bin/eidnara-host" 30 "$B"; done
  printf '  proto bound line: '; printf '%s\n' "$B" | hostrp gateway 2>&1 >/dev/null | grep '"outcome":"bound"' | cut -c1-260
  hostrp stop >/dev/null
done
