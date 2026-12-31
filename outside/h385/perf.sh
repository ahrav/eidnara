#!/usr/bin/env bash
# Outside seat h385: one organization's daemon under a store of R records, for the comparison of two builds:
# the time to write R records through the seeding mode (8 statements at a time), then 200 Finds of a term that
# every record holds, 200 Finds of a term that one record holds, and 200 Reads, each timed by the gateway's own
# log (duration_us), and the daemon's memory behind them.
# Usage: perf.sh <tip|proto> <R> <rundir>
set -u
here=$(cd "$(dirname "$0")" && pwd)
. "$here/lib.sh"
S=$(cat "$HOME/research/outside/scratch-path.txt")
tag=$1 R=$2 run=$3
case $tag in
tip) BUILD=$S/tip/build ;;
proto) BUILD=$S/proto/build ;;
*) echo "unknown build $tag" >&2; exit 2 ;;
esac
export BUILD
DIGEST=$(head -c -1 "$BUILD/payload-manifest.json" | sha256sum | cut -d ' ' -f 1)
mkdir "$run" || exit 2
o=$run/o
mk_org "$o"
started=$(start_org "$o")
touch "$o/data/eidnara/portable-seeding.marker"
seed "$o" '{"workspace":"ws","existing_project":false,"write":{"put":{"name":"first","memory":{"category":"FACT","summary":"the harbor opens at six","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}}}}' >/dev/null
rest=$(proc_row "$(daemon_pid "$o")")
cat >"$run/seed-one.sh" <<'EOF'
#!/usr/bin/env bash
# seed-one.sh <orgdir> <k>: one statement, its key printed behind its number
o=$1 k=$2
out=$(env -i PATH=/usr/bin:/bin XDG_DATA_HOME="$o/data" XDG_CONFIG_HOME="$o/config" HOME="$o/home" \
    "$BUILD/payload/bin/eidnara-host" gateway --seed "{\"workspace\":\"ws\",\"existing_project\":false,\"write\":{\"put\":{\"name\":\"n$k\",\"memory\":{\"category\":\"FACT\",\"summary\":\"the harbor ledger entry u${k}z holds the tide table of berth $k and the pilot's notes on the channel\",\"rationale\":\"kept for the comparison of two builds\",\"source_kind\":\"assistant\",\"lineage\":\"eidnara_memory\"}}}}" 2>&1)
printf '%s\t%s\n' "$k" "$out"
EOF
chmod +x "$run/seed-one.sh"
t0=$(now_ms)
seq 1 "$R" | xargs -P 8 -I{} "$run/seed-one.sh" "$o" {} >"$run/seeds.tsv"
seed_ms=$(($(now_ms) - t0))
written=$(grep -c object_id "$run/seeds.tsv")
gw_open "$o" perf '{"request_id":"b","versions":[2,1],"workspace":"ws","principal":"alice","host_session":"s-1","sources":["memory"],"operations":["find","read"]}'
for n in $(seq 1 200); do
    gw_ask "{\"find\":{\"request_id\":\"c-$n\",\"handle\":\"@H@\",\"query\":\"harbor\",\"sources\":[\"memory\"],\"limit\":32,\"deadline_ms\":5000}}"
done
last=$GW_ANSWER
for n in $(seq 1 200); do
    k=$(((n * 7919) % R + 1))
    gw_ask "{\"find\":{\"request_id\":\"u-$n\",\"handle\":\"@H@\",\"query\":\"u${k}z\",\"sources\":[\"memory\"],\"limit\":32,\"deadline_ms\":5000}}"
done
for n in $(seq 1 200); do
    k=$(((n * 104729) % R + 1))
    key=$(awk -F'\t' -v k="$k" '$1 == k {print $2}' "$run/seeds.tsv" | jq -r .object_id)
    gw_ask "{\"read\":{\"request_id\":\"r-$n\",\"handle\":\"@H@\",\"source\":\"memory\",\"key\":\"$key\",\"revision\":1,\"deadline_ms\":5000}}"
done
work=$(proc_row "$(daemon_pid "$o")")
gw_close >/dev/null
stats() { # stats <prefix>: count, median, 95th, largest of duration_us, and the outcomes
    grep -h '"answered"' "$o/gw-perf.err" | jq -r --arg p "$1" 'select(.request_id | startswith($p)) | [.duration_us, .outcome] | @tsv' |
        sort -n | awk -F'\t' '{a[NR]=$1; o[$2]++} END{printf "n=%d median_us=%d p95_us=%d max_us=%d outcomes=", NR, a[int((NR+1)/2)], a[int(NR*0.95)], a[NR]; for (k in o) printf "%s:%d ", k, o[k]}'
}
size=$(du -sb "$o/data/eidnara/context" | cut -f1)
{
    printf 'build=%s R=%s written=%s start=[%s] seed_ms=%s\n' "$tag" "$R" "$written" "$started" "$seed_ms"
    printf 'find_common %s results_of_last=%s outcome_of_last=%s\n' "$(stats c-)" "$(jq -c '.results | length' <<<"$last")" "$(jq -c '[.sources[].outcome]' <<<"$last")"
    printf 'find_unique %s\n' "$(stats u-)"
    printf 'read %s\n' "$(stats r-)"
    printf 'daemon_rest[rss pss anon file shm pc pd thp thr fd ticks]=%s\n' "$rest"
    printf 'daemon_work[rss pss anon file shm pc pd thp thr fd ticks]=%s\n' "$work"
    printf 'context_bytes=%s\n' "$size"
} >"$run/summary.txt"
stop_org "$o"
rm -rf "$o"
cat "$run/summary.txt"
