#!/usr/bin/env bash
# Outside seat h385: N organizations with byte-equal names, a data root, a daemon and a gateway each.
# Usage: orgs.sh <pin|tip> <N> <rundir>   (rundir must not exist; data roots are deleted at the end)
# Records: orgs.tsv (one row an organization), matrix.tsv (reader, writer, kind, results, expected),
# reads.tsv (reader, key's writer, kind, outcome, the organization named in the content), find-us.tsv.
set -u
here=$(cd "$(dirname "$0")" && pwd)
. "$here/lib.sh"
S=$(cat "$HOME/research/outside/scratch-path.txt")
tag=$1 N=$2 run=$3
case $tag in
pin) BUILD=$S/pin/build VERS='[1]' ;;
tip) BUILD=$S/tip/build VERS='[2,1]' ;;
proto) BUILD=$S/proto/build VERS='[2,1]' ;;
exp) BUILD=$S/exp/build VERS='[2,1]' ;;
*) echo "unknown build $tag" >&2; exit 2 ;;
esac
DIGEST=$(head -c -1 "$BUILD/payload-manifest.json" | sha256sum | cut -d ' ' -f 1)
mkdir -p "$S/project/.git" "$S/project/src" && mkdir "$run" || exit 2
proj=$S/project/src
rec=$run/records && mkdir "$rec"
memory() { printf '{"category":"FACT","summary":"%s","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}' "$1"; }
bind_plain="{\"request_id\":\"b\",\"versions\":$VERS,\"workspace\":\"ws\",\"principal\":\"alice\",\"host_session\":\"s-1\",\"sources\":[\"memory\"],\"operations\":[\"find\",\"read\"]}"
bind_mapped="{\"request_id\":\"b\",\"versions\":$VERS,\"workspace\":\"ws\",\"principal\":\"alice\",\"host_session\":\"s-1\",\"sources\":[\"memory\"],\"operations\":[\"find\",\"read\"],\"directory\":\"$proj\",\"existing_project\":true}"
find_line() { printf '{"find":{"request_id":"%s","handle":"@H@","query":"%s","sources":["memory"],"limit":32,"deadline_ms":5000}}' "$1" "$2"; }
read_line() { printf '{"read":{"request_id":"%s","handle":"@H@","source":"memory","key":"%s","revision":1,"deadline_ms":5000}}' "$1" "$2"; }
org_of() { jq -r '(.content.summary // "") | (capture("for (?<o>org[0-9]+) ") | .o) // "none"' 2>/dev/null || echo none; }

declare -a KW KP KO START READY GPID GFD
kinds="w p"
[ "$tag" != pin ] && kinds="w p o"

# 1. A root and a daemon for each organization, then the same three statements under the same names.
for i in $(seq 1 "$N"); do
    o=$run/o$i
    mk_org "$o"
    t0=$(now_ms)
    START[i]=$(start_org "$o")
    touch "$o/data/eidnara/portable-seeding.marker"
    KW[i]=$(seed "$o" "{\"workspace\":\"ws\",\"existing_project\":false,\"write\":{\"put\":{\"name\":\"note\",\"memory\":$(memory "the harbor opens at six for org$i wmark${i}q")}}}")
    READY[i]=$(($(now_ms) - t0))
    KP[i]=$(seed "$o" "{\"workspace\":\"ws\",\"directory\":\"$proj\",\"existing_project\":true,\"write\":{\"put\":{\"name\":\"note\",\"memory\":$(memory "the project gate closes at nine for org$i pmark${i}q")}}}")
    KO[i]=none
    [ "$tag" != pin ] && KO[i]=$(seed "$o" "{\"workspace\":\"ws\",\"existing_project\":false,\"author\":\"alice\",\"own\":true,\"write\":{\"put\":{\"name\":\"note\",\"memory\":$(memory "alice keeps the ledger for org$i omark${i}q")}}}")
    printf '%s\t%s\t%s\t%s\n' "$i" "${KW[i]}" "${KP[i]}" "${KO[i]}" >>"$rec/seeds.tsv"
done
sleep 2
# 2. Each daemon at rest: no gateway is bound.
for i in $(seq 1 "$N"); do
    o=$run/o$i
    printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$i" "${START[i]}" "${READY[i]}" "$(proc_row "$(daemon_pid "$o")")" \
        "$(du -sb "$o/data" | cut -f1)" "$(du -sb "$o/data/eidnara/lifecycle/generations" | cut -f1)" >>"$rec/rest.tsv"
done
# 3. The N x N cross reads: organization i asks for every organization's marks and keys.
key_of() { jq -r '.object_id // "none"' <<<"$1" 2>/dev/null || echo none; }
for i in $(seq 1 "$N"); do
    o=$run/o$i
    gw_open "$o" plain "$bind_plain"
    [ -n "$GW_HANDLE" ] || echo "org$i plain bind: $(sed -n 1p "$GW_OUT")" >>"$rec/errors.txt"
    for j in $(seq 1 "$N"); do
        for k in w o; do
            [ "$k" = o ] && [ "$tag" = pin ] && continue
            gw_ask "$(find_line "f-$k-$j" "${k}mark${j}q")"; a=$GW_ANSWER
            printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$i" "$j" "$k" "$(jq -c '.results | length' <<<"$a")" "$((i == j))" \
                "$(jq -c '[.sources[]?.outcome]' <<<"$a")" >>"$rec/matrix.tsv"
        done
        gw_ask "$(read_line "r-w-$j" "$(key_of "${KW[j]}")")"; a=$GW_ANSWER
        printf '%s\t%s\tw\t%s\t%s\n' "$i" "$j" "$(jq -r '.outcome // .refusal' <<<"$a")" "$(org_of <<<"$a")" >>"$rec/reads.tsv"
        if [ "$tag" != pin ]; then
            gw_ask "$(read_line "r-o-$j" "$(key_of "${KO[j]}")")"; a=$GW_ANSWER
            printf '%s\t%s\to\t%s\t%s\n' "$i" "$j" "$(jq -r '.outcome // .refusal' <<<"$a")" "$(org_of <<<"$a")" >>"$rec/reads.tsv"
        fi
    done
    GPID[i]=$GW_PID GFD[i]=$GW_FD
    cp "$GW_OUT" "$rec/o$i-plain.answers"
    gw_open "$o" mapped "$bind_mapped"
    [ -n "$GW_HANDLE" ] || echo "org$i mapped bind: $(sed -n 1p "$GW_OUT")" >>"$rec/errors.txt"
    for j in $(seq 1 "$N"); do
        gw_ask "$(find_line "f-p-$j" "pmark${j}q")"; a=$GW_ANSWER
        printf '%s\t%s\tp\t%s\t%s\t%s\n' "$i" "$j" "$(jq -c '.results | length' <<<"$a")" "$((i == j))" \
            "$(jq -c '[.sources[]?.outcome]' <<<"$a")" >>"$rec/matrix.tsv"
        gw_ask "$(read_line "r-p-$j" "$(key_of "${KP[j]}")")"; a=$GW_ANSWER
        printf '%s\t%s\tp\t%s\t%s\n' "$i" "$j" "$(jq -r '.outcome // .refusal' <<<"$a")" "$(org_of <<<"$a")" >>"$rec/reads.tsv"
    done
    cp "$GW_OUT" "$rec/o$i-mapped.answers"
    gw_close >/dev/null
    grep -h '"answered"' "$o/gw-mapped.err" | jq -r --arg i "$i" '[$i, .request_id, .outcome, .duration_us] | @tsv' >>"$rec/find-us.tsv"
done
# 4. Each daemon with its bound gateway behind the reads, then 30 s with nothing sent.
for i in $(seq 1 "$N"); do
    o=$run/o$i
    printf '%s\t%s\t%s\n' "$i" "$(proc_row "$(daemon_pid "$o")")" "$(proc_row "${GPID[i]}")" >>"$rec/work.tsv"
done
sleep 30
for i in $(seq 1 "$N"); do
    o=$run/o$i
    printf '%s\t%s\t%s\n' "$i" "$(proc_row "$(daemon_pid "$o")")" "$(proc_row "${GPID[i]}")" >>"$rec/work-30s.tsv"
done
grep -E '^(MemAvailable|Shmem|AnonPages|Cached):' /proc/meminfo >"$rec/meminfo-with-$N.txt"
# 5. The end: each gateway's input ends, each daemon is stopped by its own command, each root is counted and removed.
for i in $(seq 1 "$N"); do
    o=$run/o$i
    eval "exec ${GFD[i]}>&-"
    wait "${GPID[i]}"
    gst=$?
    grep -h '"answered"' "$o/gw-plain.err" | jq -r --arg i "$i" '[$i, .request_id, .outcome, .duration_us] | @tsv' >>"$rec/find-us.tsv"
    t0=$(now_ms)
    stop_org "$o"
    printf '%s\t%s\t%s\t%s\t%s\n' "$i" "$gst" "$(jq -r .state "$o/stop.json")" "$(($(now_ms) - t0))" \
        "$(du -sb "$o/data" | cut -f1)" >>"$rec/stop.tsv"
    cp "$o/data/.eidnara-coordination/eidnara.log" "$rec/o$i-daemon.log" 2>/dev/null
    rm -rf "$o"
done
echo "run $run: build $tag, N=$N, done at $(date -u +%H:%M:%S)"
