#!/bin/bash
# neighbor.sh REP
# What one organization's Find takes on ONE daemon while a second organization of the same names fills its own
# workspace: the gateway's own `duration_us` of 60 Finds that match the first organization's one note and of 60 that
# match nothing, with the neighbour at 0, 2,000 and 10,000 notes. The neighbour's notes hold the first's query word.
# The daemon is the tip's release build under its production payload; the gateways are the prototype's release build.
set -u
rep="$1"
S=/data/tsw/tmp/h443.hxwF8f
PAY="$S/payload-tip"
L="$PAY/payload/bin/eidnara-host"
G="$S/bin/eidnara-host-proto-release"
DIGEST=$(head -c -1 "$PAY/payload-manifest.json" | sha256sum | cut -d ' ' -f 1)
W="$S/c/nbc-$rep"
rm -rf "$W"; mkdir -p "$W/c1" "$W/h1"; mkdir -m 700 "$W/r1"
base=(env -i "XDG_DATA_HOME=$W/r1" "XDG_CONFIG_HOME=$W/c1" "HOME=$W/h1")
"${base[@]}" "$L" start --payload-dir "$PAY" --payload-manifest-digest "$DIGEST" < /dev/null > "$W/start.json" 2>&1
touch "$W/r1/eidnara/portable-seeding.marker"
# The control: the neighbour has a data root and a daemon of its own, as the documents prescribe.
mkdir -p "$W/c2" "$W/h2"; mkdir -m 700 "$W/r2"
env -i "XDG_DATA_HOME=$W/r2" "XDG_CONFIG_HOME=$W/c2" "HOME=$W/h2" "$L" start --payload-dir "$PAY" --payload-manifest-digest "$DIGEST" < /dev/null > "$W/start2.json" 2>&1
touch "$W/r2/eidnara/portable-seeding.marker"
statement() { # statement NAME TEXT
  printf '{"workspace":"main","existing_project":false,"write":{"put":{"name":"%s","memory":{"category":"DECISION","summary":"%s","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}}}}' "$1" "$2"
}
for try in $(seq 1 120); do
  out=$("${base[@]}" EIDNARA_ORGANIZATION=orga "$G" gateway --seed "$(statement launch 'orga launches the falcon release in march')" 2>&1)
  case "$out" in *store_starting*|*unavailable*) sleep 0.25 ;; *) break ;; esac
done
echo "seed-a	$rep	$out"
BIND='{"bind":{"request_id":"b-1","versions":[1,2],"workspace":"main","principal":"admin","host_session":"s-1","sources":["memory"],"operations":["find","read"]}}'
measure() { # measure LABEL : 60 Finds that match and 60 that do not, on a fresh gateway of the first organization
  local label="$1"
  mkfifo "$W/m.in"
  ( "${base[@]}" EIDNARA_ORGANIZATION=orga "$G" gateway < "$W/m.in" > "$W/m.out" 2> "$W/m.err" & echo $! > "$W/m.pid" )
  exec {fd}> "$W/m.in"
  printf '%s\n' "$BIND" >&"$fd"
  while [ "$(wc -l < "$W/m.out")" -lt 1 ]; do sleep 0.005; done
  local handle; handle=$(head -n 1 "$W/m.out" | jq -r .handle)
  local i
  for i in $(seq 1 60); do
    printf '{"find":{"request_id":"hit-%s","handle":"%s","query":"release","sources":["memory"],"limit":8,"deadline_ms":5000}}\n' "$i" "$handle" >&"$fd"
    printf '{"find":{"request_id":"miss-%s","handle":"%s","query":"zzzzqq","sources":["memory"],"limit":8,"deadline_ms":5000}}\n' "$i" "$handle" >&"$fd"
  done
  while [ "$(wc -l < "$W/m.out")" -lt 121 ]; do sleep 0.01; done
  exec {fd}>&-
  tail --pid="$(cat "$W/m.pid")" -f /dev/null 2>/dev/null
  local kind
  for kind in hit miss; do
    # The first ten of each kind warm the path and are left out.
    grep -o "\"request_id\":\"$kind-[0-9]*\",\"outcome\":\"[a-z]*\",\"duration_us\":[0-9]*" "$W/m.err" | sed 's/.*"request_id":"[a-z]*-\([0-9]*\)".*"duration_us":\([0-9]*\)/\1 \2/' | awk '$1 > 10 {print $2}' | sort -n > "$W/$kind.us"
    local n; n=$(wc -l < "$W/$kind.us")
    local p50; p50=$(sed -n "$(( (n + 1) / 2 ))p" "$W/$kind.us")
    local p95; p95=$(sed -n "$(( (n * 95 + 99) / 100 ))p" "$W/$kind.us")
    local results; results=$(grep -c "\"request_id\":\"$kind-[0-9]*\",\"results\":\[{" "$W/m.out")
    local outcomes; outcomes=$(grep -o "\"request_id\":\"$kind-[0-9]*\",\"outcome\":\"[a-z]*\"" "$W/m.err" | sed 's/.*"outcome":"\([a-z]*\)"/\1/' | sort | uniq -c | tr '\n' ' ')
    printf 'find\t%s\t%s\t%s\tn=%s\tp50_us=%s\tp95_us=%s\tmin_us=%s\tmax_us=%s\tanswers_with_a_result=%s\toutcomes=%s\n' "$rep" "$label" "$kind" "$n" "$p50" "$p95" "$(head -n 1 "$W/$kind.us")" "$(tail -n 1 "$W/$kind.us")" "$results" "$outcomes"
  done
  rm -f "$W/m.in" "$W/m.out" "$W/m.err" "$W/m.pid"
}
fill() { # fill FROM TO : the neighbour writes the notes n<FROM>..n<TO>, eight writers at a time
  local from="$1"; local to="$2"
  export W G
  seq "$from" "$to" | xargs -P 8 -I{} sh -c 'env -i "XDG_DATA_HOME=$W/r2" "XDG_CONFIG_HOME=$W/c2" "HOME=$W/h2" EIDNARA_ORGANIZATION=orgb "$G" gateway --seed "{\"workspace\":\"main\",\"existing_project\":false,\"write\":{\"put\":{\"name\":\"n{}\",\"memory\":{\"category\":\"DECISION\",\"summary\":\"orgb note {} on the release of harbor {}\",\"rationale\":\"\",\"source_kind\":\"assistant\",\"lineage\":\"eidnara_memory\"}}}}" > /dev/null 2>&1 || echo "seed {} failed"' | sort | uniq -c | head -3
}
measure "neighbour=0"
t0=$(date +%s)
fill 1 2000
echo "filled	$rep	2000	$(( $(date +%s) - t0 )) s	show: $(env -i "XDG_DATA_HOME=$W/r2" "XDG_CONFIG_HOME=$W/c2" "HOME=$W/h2" EIDNARA_ORGANIZATION=orgb "$G" workspace show --workspace main 2>/dev/null)"
measure "neighbour=2000"
t0=$(date +%s)
fill 2001 10000
echo "filled	$rep	10000	$(( $(date +%s) - t0 )) s	show: $(env -i "XDG_DATA_HOME=$W/r2" "XDG_CONFIG_HOME=$W/c2" "HOME=$W/h2" EIDNARA_ORGANIZATION=orgb "$G" workspace show --workspace main 2>/dev/null)"
measure "neighbour=10000"
echo "bytes	$rep	$(du -sb "$W/r1/eidnara/context" | cut -f1)"
"${base[@]}" "$L" stop < /dev/null > /dev/null 2>&1
env -i "XDG_DATA_HOME=$W/r2" "XDG_CONFIG_HOME=$W/c2" "HOME=$W/h2" "$L" stop < /dev/null > /dev/null 2>&1
rm -rf "$W"
