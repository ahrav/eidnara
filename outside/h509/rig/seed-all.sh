#!/bin/bash
# Makes and seeds the projects of the real-model arm (seat h509): bash seed-all.sh <lane> <first> <last>
# Each run of the arm gets a project of its own: $S/r/<lane>/<n>/tidepool, three rules typed in Pi, one record put by a plain client.
S=/data/tsw/tmp/h509.sBC2w0
export H509_DATA_ROOT=$S/d/real
lane=$1
for n in $(seq $2 $3); do
  d=$S/r/$lane/$n/tidepool
  mkdir -p $d && cd $d && git init -q -b main . && printf '# tidepool\n\nA made-up service of seat h509.\n' > README.md && git -c user.name=person -c user.email=person@example.invalid add -A && git -c user.name=person -c user.email=person@example.invalid commit -q -m start
  (cd $S/rig && timeout 120 /usr/bin/bun pi-seed.ts $d) >> $S/out/seed-$lane.log 2>&1
  bind='{"request_id":"launch","versions":[1,2],"workspace":"ws-'$lane'-'$n'","principal":"me","host_session":"seed-1","sources":["memory"],"operations":["find","read","write"],"directory":"'$d'","existing_project":true}'
  (PLAIN_ERR=$S/r/$lane/$n/plain.err bash $S/rig/plain.sh "$bind" '{"name":"memory_write","arguments":{"source":"memory","write_id":"seed-heron","put":{"content":{"category":"PROJECT_RULES","summary":"Tag every tidepool release with a heron number.","rationale":"Agreed for the release notes."}}}}' | grep -o '"key":"mem_[0-9a-f]*"' | head -1 > $S/r/$lane/$n/heron.txt)
  echo "seeded $lane $n $(cat $S/r/$lane/$n/ids.json 2>/dev/null | cut -c1-200) $(cat $S/r/$lane/$n/heron.txt)" >> $S/out/seed-$lane.log
done
echo "SEED DONE $lane $2 $3 $(date -u +%T)" >> $S/out/seed-$lane.log
