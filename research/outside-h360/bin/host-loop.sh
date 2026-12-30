#!/usr/bin/env bash
# host-loop.sh: the second half of O3.2 as a host has to write it on today's road. The source is a directory of the
# seat's own: one file a record (first line the title, which is the permitted metadata; the rest the content), a
# revision beside it, and a list of the records this reader may open. The host keeps an index of pointers (id,
# revision, title), sends it as candidates, and for each result rechecks access, rereads the record and compares the
# revision, as the contract's sentence under "Records the host owns" tells it. Between the index and the question the
# source changes in six ways.
set -u
. /data/tsw/tmp/h360.eVDwVg/bin/env.sh
src=$S/src; out=$S/out/loop; rm -rf "$src"; mkdir -p "$src" "$out"
put() { printf '%s\n%s\n' "$2" "$3" > "$src/$1.txt"; printf '%s\n' "$4" > "$src/$1.rev"; }
put r1 'harbor schedule, winter' 'CONTENT-r1: gates open at six' 7
put r2 'harbor schedule, summer' 'CONTENT-r2: gates open at five' 3
put r3 'harbor schedule, storm days' 'CONTENT-r3: gates stay shut' 12
put r4 'harbor schedule, holidays' 'CONTENT-r4: gates open at nine' 2
put r5 'harbor schedule, night shift' 'CONTENT-r5: one gate only' 5
put r6 'lighthouse keys' 'CONTENT-r6: with the keeper' 1
printf '%s\n' r1 r2 r3 r4 r5 r6 > "$src/acl"
# the host's index of pointers, taken now
for f in "$src"/*.txt; do id=$(basename "$f" .txt); printf '%s\t%s\t%s\n' "$id" "$(cat "$src/$id.rev")" "$(head -1 "$f")"; done > "$out/index.tsv"
# the source moves on
put r2 'harbor schedule, summer' 'CONTENT-r2: gates open at four' 4            # content changed, title kept
put r3 'storm rules' 'CONTENT-r3: gates stay shut' 13                           # title changed: no longer a match
sed -i '/^r4$/d' "$src/acl"                                                    # access taken back
rm -f "$src/r5.txt" "$src/r5.rev"                                               # deleted
put r7 'harbor schedule, harbor master, schedule office' 'CONTENT-r7: new' 1   # new record, not in the index
coproc GW { host gateway 2> "$out/gateway.err"; }
wfd=${GW[1]}; rfd=${GW[0]}
printf '%s\n' '{"bind":{"request_id":"b-1","versions":[2],"workspace":"ws-h360","principal":"engineer","host_session":"loop","sources":["host_records"],"operations":["find"]}}' >&"$wfd"
IFS= read -r bound <&"$rfd"; h=$(printf '%s' "$bound" | jq -r .handle)
jq -Rn --arg h "$h" '{find:{request_id:"loop-1",handle:$h,query:"harbor schedule",sources:["host_records"],limit:10,deadline_ms:2000,candidates:[inputs|split("\t")|{source:"host_records",key:.[0],revision:(.[1]|tonumber),fields:[.[2]]}]}}' -c "$out/index.tsv" >&"$wfd"
IFS= read -r answer <&"$rfd"; eval "exec ${wfd}>&-"
printf 'the report: %s\n' "$(printf '%s' "$answer" | jq -c .sources)"
printf '%s' "$answer" | jq -r '.results[]|[.key,.revision]|@tsv' | while IFS=$'\t' read -r key rev; do
  if ! grep -qx "$key" "$src/acl"; then verdict='access is gone: dropped'
  elif [ ! -f "$src/$key.txt" ]; then verdict='the record is gone: dropped'
  elif [ "$(cat "$src/$key.rev")" = "$rev" ]; then verdict="same revision: used as ranked ($(sed -n 2p "$src/$key.txt"))"
  elif head -1 "$src/$key.txt" | grep -qi 'harbor\|schedule'; then verdict="revision $(cat "$src/$key.rev") now: fetched again and used ($(sed -n 2p "$src/$key.txt"))"
  else verdict="revision $(cat "$src/$key.rev") now, and its title holds no word of the question any more: the host decides"; fi
  printf 'result %s at revision %s -> %s\n' "$key" "$rev" "$verdict"
done
printf 'never a result: r7, which the index did not hold\n'
printf 'bytes of the records under the data root and in the log: %s\n' "$(grep -r -a -c -F 'CONTENT-r' $ROOT "$out/gateway.err" | awk -F: '{s+=$NF} END{print s}')"
