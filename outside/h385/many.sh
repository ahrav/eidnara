#!/usr/bin/env bash
# Outside seat h385: many organizations at once, to look for a bound on N. Each gets a root and a daemon (started one
# after the other, or all at once with `par`), one note under equal names, and a gateway that asks for its own mark
# and for its two neighbours' marks and keys. Records: starts.tsv, matrix.tsv, reads.tsv, rest.tsv, summary.txt.
# Usage: many.sh <tip|proto> <N> <seq|par> <rundir>
set -u
here=$(cd "$(dirname "$0")" && pwd)
. "$here/lib.sh"
S=$(cat "$HOME/research/outside/scratch-path.txt")
tag=$1 N=$2 mode=$3 run=$4
BUILD=$S/$tag/build
DIGEST=$(head -c -1 "$BUILD/payload-manifest.json" | sha256sum | cut -d ' ' -f 1)
mkdir "$run" || exit 2
rec=$run/records && mkdir "$rec"
memory() { printf '{"category":"FACT","summary":"%s","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}' "$1"; }
bind='{"request_id":"b","versions":[2,1],"workspace":"ws","principal":"alice","host_session":"s-1","sources":["memory"],"operations":["find","read"]}'
t0=$(now_ms)
for i in $(seq 1 "$N"); do
    mk_org "$run/o$i"
    if [ "$mode" = par ]; then
        (printf '%s\t%s\n' "$i" "$(start_org "$run/o$i")" >"$run/o$i/started.tsv") &
    else
        printf '%s\t%s\n' "$i" "$(start_org "$run/o$i")" >"$run/o$i/started.tsv"
    fi
done
wait
all_ms=$(($(now_ms) - t0))
cat "$run"/o*/started.tsv | sort -n >"$rec/starts.tsv"
for i in $(seq 1 "$N"); do
    o=$run/o$i
    touch "$o/data/eidnara/portable-seeding.marker"
    key=$(seed "$o" "{\"workspace\":\"ws\",\"existing_project\":false,\"write\":{\"put\":{\"name\":\"note\",\"memory\":$(memory "the harbor opens at six for org$i wmark${i}q")}}}" | jq -r '.object_id // "none"' 2>/dev/null)
    gw_open "$o" g "$bind"
    for j in "$i" $((i % N + 1)) $(((i + N - 2) % N + 1)); do
        gw_ask "{\"find\":{\"request_id\":\"f-$j\",\"handle\":\"@H@\",\"query\":\"wmark${j}q\",\"sources\":[\"memory\"],\"limit\":32,\"deadline_ms\":5000}}"
        printf '%s\t%s\t%s\t%s\n' "$i" "$j" "$(jq -c '.results | length' <<<"$GW_ANSWER")" "$((i == j))" >>"$rec/matrix.tsv"
    done
    gw_ask "{\"read\":{\"request_id\":\"r\",\"handle\":\"@H@\",\"source\":\"memory\",\"key\":\"$key\",\"revision\":1,\"deadline_ms\":5000}}"
    printf '%s\t%s\t%s\n' "$i" "$(jq -r '.outcome // .refusal' <<<"$GW_ANSWER")" "$(jq -r '(.content.summary // "") | (capture("for (?<o>org[0-9]+) ") | .o) // "none"' <<<"$GW_ANSWER" 2>/dev/null)" >>"$rec/reads.tsv"
    gw_close >/dev/null
    rm -f "$o/gw-g.in"
done
sleep 5
for i in $(seq 1 "$N"); do printf '%s\t%s\n' "$i" "$(proc_row "$(daemon_pid "$run/o$i")")" >>"$rec/rest.tsv"; done
grep -E '^(MemAvailable|AnonPages|Shmem):' /proc/meminfo >"$rec/meminfo.txt"
ps -eo pid,nlwp,cmd | awk '/eidnara-host serve/ && !/awk/ {n++; t+=$2} END{printf "daemons=%d threads=%d\n", n, t}' >"$rec/processes.txt"
stopped=0
for i in $(seq 1 "$N"); do stop_org "$run/o$i"; [ "$(jq -r .state "$run/o$i/stop.json")" = stopped ] && stopped=$((stopped + 1)); rm -rf "$run/o$i"; done
{
    printf 'build=%s N=%s mode=%s all_started_ms=%s running=%s stopped=%s\n' "$tag" "$N" "$mode" "$all_ms" "$(awk -F'\t' '$2 ~ / running$/' "$rec/starts.tsv" | wc -l)" "$stopped"
    cut -f2 "$rec/starts.tsv" | cut -d' ' -f1 | sort -n | awk '{a[NR]=$1} END{printf "start_ms: min=%d median=%d max=%d\n", a[1], a[int((NR+1)/2)], a[NR]}'
    printf 'finds=%s not_as_required=%s reads=%s reads_of_another=%s\n' "$(wc -l <"$rec/matrix.tsv")" "$(awk -F'\t' '$3 != $4' "$rec/matrix.tsv" | wc -l)" "$(wc -l <"$rec/reads.tsv")" "$(awk -F'\t' '$2 != "content" || $3 != "org" $1' "$rec/reads.tsv" | wc -l)"
    cut -f2 "$rec/rest.tsv" | awk '{p+=$2; a+=$3; f+=$4; h+=$8} END{printf "daemons: pss_sum_mb=%.0f mean_mb=%.1f anon=%.1f file=%.1f thp=%.1f\n", p/1024, p/NR/1024, a/NR/1024, f/NR/1024, h/NR/1024}'
    cat "$rec/processes.txt"
} | tee "$rec/summary.txt"
