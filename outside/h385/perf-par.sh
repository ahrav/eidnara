#!/usr/bin/env bash
# Outside seat h385: one daemon under G gateways at once, for the comparison of two builds. R records are written
# (eight statements at a time), then each of G gateways is bound and sent F Finds of a term that every record holds in
# one piece, so that the daemon serves G callers at once. Printed: the seconds from the first Find's send to the last
# answer, and the median and 95th of the gateways' own `duration_us`.
# Usage: perf-par.sh <tip|proto> <R> <G> <F> <rundir>
set -u
here=$(cd "$(dirname "$0")" && pwd)
. "$here/lib.sh"
S=$(cat "$HOME/research/outside/scratch-path.txt")
tag=$1 R=$2 G=$3 F=$4 run=$5
BUILD=$S/$tag/build
export BUILD
DIGEST=$(head -c -1 "$BUILD/payload-manifest.json" | sha256sum | cut -d ' ' -f 1)
mkdir "$run" || exit 2
o=$run/o
mk_org "$o"
start_org "$o" >/dev/null
touch "$o/data/eidnara/portable-seeding.marker"
seed "$o" '{"workspace":"ws","existing_project":false,"write":{"put":{"name":"first","memory":{"category":"FACT","summary":"the harbor opens at six","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}}}}' >/dev/null
cat >"$run/seed-one.sh" <<'EOF'
#!/usr/bin/env bash
o=$1 k=$2
env -i PATH=/usr/bin:/bin XDG_DATA_HOME="$o/data" XDG_CONFIG_HOME="$o/config" HOME="$o/home" \
    "$BUILD/payload/bin/eidnara-host" gateway --seed "{\"workspace\":\"ws\",\"existing_project\":false,\"write\":{\"put\":{\"name\":\"n$k\",\"memory\":{\"category\":\"FACT\",\"summary\":\"the harbor ledger entry u${k}z holds the tide table of berth $k and the pilot's notes on the channel\",\"rationale\":\"kept for the comparison of two builds\",\"source_kind\":\"assistant\",\"lineage\":\"eidnara_memory\"}}}}" >/dev/null 2>&1
EOF
chmod +x "$run/seed-one.sh"
seq 1 "$R" | xargs -P 8 -I{} "$run/seed-one.sh" "$o" {}
bind='{"request_id":"b","versions":[2,1],"workspace":"ws","principal":"alice","host_session":"s-1","sources":["memory"],"operations":["find","read"]}'
: >"$run/go"
t0=$(now_ms)
for g in $(seq 1 "$G"); do
    (
        gw_open "$o" "g$g" "${bind/s-1/s-$g}"
        batch=""
        for n in $(seq 1 "$F"); do
            batch="$batch{\"find\":{\"request_id\":\"c-$n\",\"handle\":\"$GW_HANDLE\",\"query\":\"harbor\",\"sources\":[\"memory\"],\"limit\":32,\"deadline_ms\":5000}}"$'\n'
        done
        while [ ! -e "$run/start" ]; do sleep 0.005; done
        printf '%s' "$batch" >&"$GW_FD"
        await_lines "$GW_OUT" $((F + 1)) 120000
        gw_close >/dev/null
    ) &
done
sleep 2
t1=$(now_ms)
: >"$run/start"
wait
wall=$(($(now_ms) - t1))
work=$(proc_row "$(daemon_pid "$o")")
faults=$(awk '{printf "minor_faults=%s user_ticks=%s system_ticks=%s", $10, $14, $15}' "/proc/$(daemon_pid "$o")/stat")
cat "$o"/gw-g*.err | grep '"answered"' | jq -r 'select(.request_id | startswith("c-")) | [.duration_us, .outcome] | @tsv' | sort -n |
    awk -F'\t' -v w="$wall" -v tag="$tag" -v g="$G" -v f="$F" -v r="$R" '{a[NR]=$1; o[$2]++} END{printf "build=%s R=%s gateways=%s finds=%d wall_ms=%s finds_per_s=%.0f median_us=%d p95_us=%d outcomes=", tag, r, g, NR, w, NR*1000/w, a[int((NR+1)/2)], a[int(NR*0.95)]; for (k in o) printf "%s:%d ", k, o[k]; print ""}' | tee "$run/summary.txt"
printf 'daemon[rss pss anon file shm pc pd thp thr fd ticks]=%s %s\n' "$work" "$faults" | tee -a "$run/summary.txt"
stop_org "$o"
rm -rf "$o"
