# seat h458: the scenario helpers on the prototype build: lib.sh with the prototype's program in the place of the tip's
. /data/tsw/tmp/h458.eGXHmV/lib.sh
. /data/tsw/tmp/h458.eGXHmV/envp.sh
tip="$proto"; export GWBIN="$proto/build/payload/bin/eidnara-host"
host() { hostp "$@"; }
# boundraw: one Bind on a new gateway, the gateway's line of the bound Bind; boundline: the same into the log, its two times masked
boundraw() { printf '%s\n' "$(jq -c -n --argjson b "$BIND" '{bind: ({request_id:"b-1"} + $b)}')" | hostp gateway 2>&1 >/dev/null | grep '"outcome":"bound"'; }
boundline() { boundraw | sed -E 's/"(duration_us|wait_us)":[0-9]+/"\1":N/g' | tee -a $W; }
# keeps: the host keeps the position that the bound line names; held: the prototype's read of it against the store that stands
keeps() { boundraw > "$S/bound.raw"; sed -E 's/"(duration_us|wait_us)":[0-9]+/"\1":N/g' "$S/bound.raw" | tee -a $W; jq -r '[.store,(.position|tostring),.chain]|join(":")' "$S/bound.raw" > "$S/host.kept"; echo "host keeps: $(cat $S/host.kept)" | tee -a $W; }
held() { echo "\$ host workspace show --workspace ws-h --kept $(cat $S/host.kept)" | tee -a $W; hostp workspace show --workspace ws-h --kept "$(cat $S/host.kept)" 2>&1 | head -3 | tee -a $W; }
# own <tag>: the workspace's own position from the bound line of BIND, kept in a file of the tag; ownheld <tag> <workspace show arguments>: the prototype's read of it
own() { boundraw > "$S/bound.$1"; sed -E 's/"(duration_us|wait_us)":[0-9]+/"\1":N/g' "$S/bound.$1" | tee -a $W; jq -r '[.store,(.own_count|tostring),.own_chain]|join(":")' "$S/bound.$1" > "$S/own.$1"; }
ownheld() { local t=$1; shift; echo "\$ host workspace show $* --kept-own $(cat $S/own.$t)" | tee -a $W; hostp workspace show "$@" --kept-own "$(cat $S/own.$t)" 2>&1 | head -1 | tee -a $W; }
