#!/bin/bash
# Seat h423: what one new record costs a host with R readers on a real build: one gateway process, one Bind and one
# `refer` line a reader, one after the other. fan.sh <R> <tag>. ROOT, GW and S come from the environment.
R=$1; tag=$2; OUT=$S/out
: > "$OUT/$tag.fan"
start=$(date +%s.%N)
for i in $(seq 1 "$R"); do
  coproc G { HOME="$S/home" XDG_CONFIG_HOME="$S/home/.config" XDG_DATA_HOME="$ROOT" EIDNARA_HOST_TEST_ALLOW_SELF_EXEC=1 "$GW" gateway 2>/dev/null; }
  printf '{"bind":{"request_id":"b-%s","versions":[2],"workspace":"team-a","principal":"reader-%s","host_session":"fan","sources":["host_references"],"operations":["find","write"]}}\n' "$i" "$i" >&"${G[1]}"
  IFS= read -r -t 70 bound <&"${G[0]}"
  handle=${bound#*\"handle\":\"}; handle=${handle%%\"*}
  printf '{"write":{"request_id":"w-%s","handle":"%s","source":"host_references","write_id":"fan-%s","deadline_ms":1000,"refer":{"key":"doc-new","revision":1,"order":1,"fields":["harbor"]}}}\n' "$i" "$handle" "$i" >&"${G[1]}"
  IFS= read -r -t 10 answer <&"${G[0]}"
  exec {G[1]}>&-
  wait "$G_PID"
  printf '%s\t%s\n' "${bound/$handle/@H@}" "$answer" >> "$OUT/$tag.fan"
done
end=$(date +%s.%N)
bound=$(grep -c '"handle"' "$OUT/$tag.fan"); denied=$(grep -c '"outcome":"denied"' "$OUT/$tag.fan")
awk -v s="$start" -v e="$end" -v r="$R" -v b="$bound" -v d="$denied" 'BEGIN{printf "readers %d: %.2f s in all, %.1f ms a reader; Binds bound %d, refer lines answered denied %d\n", r, e-s, (e-s)*1000/r, b, d}'
