#!/bin/bash
# Seat h423: K gateways held bound at once, each for another reader, then one more Bind. held.sh <K> <tag>
K=$1; tag=$2; OUT=$S/out
run() { HOME="$S/home" XDG_CONFIG_HOME="$S/home/.config" XDG_DATA_HOME="$ROOT" EIDNARA_HOST_TEST_ALLOW_SELF_EXEC=1 "$GW" gateway 2>/dev/null; }
bind() { printf '{"bind":{"request_id":"b-%s","versions":[2],"workspace":"team-a","principal":"reader-%s","host_session":"held","sources":["host_references"],"operations":["find","write"]}}\n' "$1" "$1"; }
pids=
for i in $(seq 1 "$K"); do
  ( bind "$i"; sleep 8 ) | run > "$OUT/$tag.held.$i" &
  pids="$pids $!"
done
sleep 3
start=$(date +%s.%N)
more=$(bind more | run)
end=$(date +%s.%N)
wait $pids
bound=$(cat "$OUT/$tag".held.* | grep -c '"handle"')
rm -f "$OUT/$tag".held.*
awk -v s="$start" -v e="$end" -v k="$K" -v b="$bound" 'BEGIN{printf "held %d gateways, bound %d; one more Bind answered after %.2f s: ", k, b, e-s}'
printf '%s\n' "$more" | sed 's/"handle":"[^"]*"/"handle":"@H@"/'
