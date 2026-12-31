#!/bin/bash
# neighbor-during.sh MODE REP
# What one organization's Find answers and takes WHILE a neighbour of the same names writes 10,000 notes, eight writers
# at a time. MODE=same: the neighbour is an organization on A's daemon. MODE=own: the neighbour has a data root and a
# daemon of its own. A sends one Find that matches its one note every 50 ms through one bound gateway, from the start
# of the neighbour's writes to their end; each answer's source report and the gateway's `duration_us` are kept.
# The daemon is the tip's release build under its production payload; the gateways are the prototype's release build.
set -u
mode="$1"; rep="$2"
S=/data/tsw/tmp/h443.hxwF8f
PAY="$S/payload-tip"
L="$PAY/payload/bin/eidnara-host"
G="$S/bin/eidnara-host-proto-release"
DIGEST=$(head -c -1 "$PAY/payload-manifest.json" | sha256sum | cut -d ' ' -f 1)
W="$S/c/nd-$mode-$rep"
rm -rf "$W"; mkdir -p "$W/c1" "$W/h1" "$W/c2" "$W/h2"; mkdir -m 700 "$W/r1" "$W/r2"
base=(env -i "XDG_DATA_HOME=$W/r1" "XDG_CONFIG_HOME=$W/c1" "HOME=$W/h1")
"${base[@]}" "$L" start --payload-dir "$PAY" --payload-manifest-digest "$DIGEST" < /dev/null > "$W/start.json" 2>&1
touch "$W/r1/eidnara/portable-seeding.marker"
fillroot=1
if [ "$mode" = own ]; then
  env -i "XDG_DATA_HOME=$W/r2" "XDG_CONFIG_HOME=$W/c2" "HOME=$W/h2" "$L" start --payload-dir "$PAY" --payload-manifest-digest "$DIGEST" < /dev/null > "$W/start2.json" 2>&1
  touch "$W/r2/eidnara/portable-seeding.marker"
  fillroot=2
fi
for try in $(seq 1 120); do
  out=$("${base[@]}" EIDNARA_ORGANIZATION=orga "$G" gateway --seed '{"workspace":"main","existing_project":false,"write":{"put":{"name":"launch","memory":{"category":"DECISION","summary":"orga launches the falcon release in march","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}}}}' 2>&1)
  case "$out" in *store_starting*|*unavailable*) sleep 0.25 ;; *) break ;; esac
done
# The neighbour's first write waits for its own store where it has one.
for try in $(seq 1 120); do
  out=$(env -i "XDG_DATA_HOME=$W/r$fillroot" "XDG_CONFIG_HOME=$W/c$fillroot" "HOME=$W/h$fillroot" EIDNARA_ORGANIZATION=orgb "$G" gateway --seed '{"workspace":"main","existing_project":false,"write":{"put":{"name":"n0","memory":{"category":"DECISION","summary":"orgb note 0 on the release of harbor 0","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}}}}' 2>&1)
  case "$out" in *store_starting*|*unavailable*) sleep 0.25 ;; *) break ;; esac
done
mkfifo "$W/m.in"
( "${base[@]}" EIDNARA_ORGANIZATION=orga "$G" gateway < "$W/m.in" > "$W/m.out" 2> "$W/m.err" & echo $! > "$W/m.pid" )
exec {fd}> "$W/m.in"
printf '%s\n' '{"bind":{"request_id":"b-1","versions":[1,2],"workspace":"main","principal":"admin","host_session":"s-1","sources":["memory"],"operations":["find","read"]}}' >&"$fd"
while [ "$(wc -l < "$W/m.out")" -lt 1 ]; do sleep 0.005; done
handle=$(head -n 1 "$W/m.out" | jq -r .handle)
export W G fillroot
( seq 1 10000 | xargs -P 8 -I{} sh -c 'env -i "XDG_DATA_HOME=$W/r$fillroot" "XDG_CONFIG_HOME=$W/c$fillroot" "HOME=$W/h$fillroot" EIDNARA_ORGANIZATION=orgb "$G" gateway --seed "{\"workspace\":\"main\",\"existing_project\":false,\"write\":{\"put\":{\"name\":\"n{}\",\"memory\":{\"category\":\"DECISION\",\"summary\":\"orgb note {} on the release of harbor {}\",\"rationale\":\"\",\"source_kind\":\"assistant\",\"lineage\":\"eidnara_memory\"}}}}" > /dev/null 2>&1 || echo "seed {} failed"' > "$W/fill.out" 2>&1; date +%s > "$W/fill.done" ) &
t0=$(date +%s)
sent=0
while [ ! -f "$W/fill.done" ]; do
  sent=$(( sent + 1 ))
  printf '{"find":{"request_id":"d-%s","handle":"%s","query":"release","sources":["memory"],"limit":8,"deadline_ms":5000}}\n' "$sent" "$handle" >&"$fd"
  sleep 0.05
done
secs=$(( $(date +%s) - t0 ))
while [ "$(wc -l < "$W/m.out")" -lt $(( sent + 1 )) ]; do sleep 0.01; done
exec {fd}>&-
tail --pid="$(cat "$W/m.pid")" -f /dev/null 2>/dev/null
reports=$(tail -n +2 "$W/m.out" | jq -r '(.sources[0].outcome // "none") + "/" + (.sources[0].freshness // "none") + "/results=" + ((.results // []) | length | tostring) + (if .refusal then "/refusal=" + .refusal else "" end)' | sort | uniq -c | tr '\n' ';')
grep -o '"request_id":"d-[0-9]*","outcome":"[a-z]*","duration_us":[0-9]*' "$W/m.err" | sed 's/.*"duration_us":\([0-9]*\)/\1/' | sort -n > "$W/d.us"
n=$(wc -l < "$W/d.us")
p50=$(sed -n "$(( (n + 1) / 2 ))p" "$W/d.us"); p95=$(sed -n "$(( (n * 95 + 99) / 100 ))p" "$W/d.us"); p99=$(sed -n "$(( (n * 99 + 99) / 100 ))p" "$W/d.us")
printf 'during\t%s\t%s\tfinds=%s\tseconds=%s\tp50_us=%s\tp95_us=%s\tp99_us=%s\tmax_us=%s\treports=%s\tfailed_seeds=%s\n' "$mode" "$rep" "$n" "$secs" "$p50" "$p95" "$p99" "$(tail -n 1 "$W/d.us")" "$reports" "$(grep -c failed "$W/fill.out")"
"${base[@]}" "$L" stop < /dev/null > /dev/null 2>&1
if [ "$mode" = own ]; then env -i "XDG_DATA_HOME=$W/r2" "XDG_CONFIG_HOME=$W/c2" "HOME=$W/h2" "$L" stop < /dev/null > /dev/null 2>&1; fi
rm -rf "$W"
