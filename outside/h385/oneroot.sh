#!/usr/bin/env bash
# Outside seat h385: the control arrangement. N organizations as N unmapped workspaces of ONE data root
# and ONE daemon; the host tells them apart by the workspace id alone (org<i>-ws), every other name equal.
# Usage: oneroot.sh <pin|tip> <N> <rundir>
set -u
here=$(cd "$(dirname "$0")" && pwd)
. "$here/lib.sh"
S=$(cat "$HOME/research/outside/scratch-path.txt")
tag=$1 N=$2 run=$3
case $tag in
pin) BUILD=$S/pin/build VERS='[1]' HOLD=4 ;;
tip) BUILD=$S/tip/build VERS='[2,1]' HOLD=15 ;;
proto) BUILD=$S/proto/build VERS='[2,1]' HOLD=15 ;;
*) echo "unknown build $tag" >&2; exit 2 ;;
esac
DIGEST=$(head -c -1 "$BUILD/payload-manifest.json" | sha256sum | cut -d ' ' -f 1)
mkdir "$run" || exit 2
rec=$run/records && mkdir "$rec"
memory() { printf '{"category":"FACT","summary":"%s","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}' "$1"; }
bind_of() { printf '{"request_id":"b","versions":%s,"workspace":"org%s-ws","principal":"alice","host_session":"s-1","sources":["memory"],"operations":["find","read"]}' "$VERS" "$1"; }
find_line() { printf '{"find":{"request_id":"%s","handle":"@H@","query":"%s","sources":["memory"],"limit":32,"deadline_ms":5000}}' "$1" "$2"; }
read_line() { printf '{"read":{"request_id":"%s","handle":"@H@","source":"memory","key":"%s","revision":1,"deadline_ms":5000}}' "$1" "$2"; }
org_of() { jq -r '(.content.summary // "") | (capture("for (?<o>org[0-9]+) ") | .o) // "none"' 2>/dev/null || echo none; }
key_of() { jq -r '.object_id // "none"' <<<"$1" 2>/dev/null || echo none; }
declare -a KW KO GPID GFD

o=$run/o
mk_org "$o"
t0=$(now_ms)
started=$(start_org "$o")
touch "$o/data/eidnara/portable-seeding.marker"
for i in $(seq 1 "$N"); do
    KW[i]=$(seed "$o" "{\"workspace\":\"org$i-ws\",\"existing_project\":false,\"write\":{\"put\":{\"name\":\"note\",\"memory\":$(memory "the harbor opens at six for org$i wmark${i}q")}}}")
    [ "$i" = 1 ] && ready=$(($(now_ms) - t0))
    KO[i]=none
    [ "$tag" != pin ] && KO[i]=$(seed "$o" "{\"workspace\":\"org$i-ws\",\"existing_project\":false,\"author\":\"alice\",\"own\":true,\"write\":{\"put\":{\"name\":\"note\",\"memory\":$(memory "alice keeps the ledger for org$i omark${i}q")}}}")
    printf '%s\t%s\t%s\n' "$i" "${KW[i]}" "${KO[i]}" >>"$rec/seeds.tsv"
done
sleep 2
printf '%s\t%s\t%s\t%s\t%s\n' "$started" "$ready" "$(proc_row "$(daemon_pid "$o")")" \
    "$(du -sb "$o/data" | cut -f1)" "$(du -sb "$o/data/eidnara/lifecycle/generations" | cut -f1)" >"$rec/rest.tsv"
for i in $(seq 1 "$N"); do
    gw_open "$o" "m$i" "$(bind_of "$i")"
    [ -n "$GW_HANDLE" ] || echo "org$i bind: $(sed -n 1p "$GW_OUT")" >>"$rec/errors.txt"
    for j in $(seq 1 "$N"); do
        for k in w o; do
            [ "$k" = o ] && [ "$tag" = pin ] && continue
            gw_ask "$(find_line "f-$k-$j" "${k}mark${j}q")"; a=$GW_ANSWER
            printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$i" "$j" "$k" "$(jq -c '.results | length' <<<"$a")" "$((i == j))" \
                "$(jq -c '[.sources[]?.outcome]' <<<"$a")" >>"$rec/matrix.tsv"
            key=$(key_of "${KW[j]}")
            [ "$k" = o ] && key=$(key_of "${KO[j]}")
            gw_ask "$(read_line "r-$k-$j" "$key")"; a=$GW_ANSWER
            printf '%s\t%s\t%s\t%s\t%s\n' "$i" "$j" "$k" "$(jq -r '.outcome // .refusal' <<<"$a")" "$(org_of <<<"$a")" >>"$rec/reads.tsv"
        done
    done
    gw_close >/dev/null
    grep -h '"answered"' "$o/gw-m$i.err" | jq -r --arg i "$i" '[$i, .request_id, .outcome, .duration_us] | @tsv' >>"$rec/find-us.tsv"
    rm -f "$o/gw-m$i.in" "$o/gw-m$i.out" "$o/gw-m$i.err"
done
# The daemon with as many gateways bound at once as it serves beside one free connection.
K=$N
[ "$K" -gt "$HOLD" ] && K=$HOLD
for i in $(seq 1 "$K"); do
    gw_open "$o" "h$i" "$(bind_of "$i")"
    gw_ask "$(find_line "f-w-$i" "wmark${i}q")"
    GPID[i]=$GW_PID GFD[i]=$GW_FD
done
{ printf 'daemon\t%s\n' "$(proc_row "$(daemon_pid "$o")")"; for i in $(seq 1 "$K"); do printf 'gateway%s\t%s\n' "$i" "$(proc_row "${GPID[i]}")"; done; } >"$rec/work.tsv"
sleep 30
{ printf 'daemon\t%s\n' "$(proc_row "$(daemon_pid "$o")")"; for i in $(seq 1 "$K"); do printf 'gateway%s\t%s\n' "$i" "$(proc_row "${GPID[i]}")"; done; } >"$rec/work-30s.tsv"
for i in $(seq 1 "$K"); do eval "exec ${GFD[i]}>&-"; done
for i in $(seq 1 "$K"); do wait "${GPID[i]}"; done
stop_org "$o"
printf '%s\t%s\n' "$(jq -r .state "$o/stop.json")" "$(du -sb "$o/data" | cut -f1)" >"$rec/stop.tsv"
cp "$o/data/.eidnara-coordination/eidnara.log" "$rec/daemon.log" 2>/dev/null
rm -rf "$o"
echo "run $run: build $tag, one root, N=$N, held $K, done at $(date -u +%H:%M:%S)"
