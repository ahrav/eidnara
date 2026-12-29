#!/bin/sh
# seat h260: one more cold check at 50,000 with the final program, keeping the JSON for the phase split; then the ten doctor rules, cold and warm.
S=/data/tsw/tmp/h260.FVfAD5
C=/home/tsw/research/outside/h260/rootcheck
PATH=/opt/node/line-24/bin:$PATH
export PATH
cd "$C" || exit 1
evict() {
    find "$1" -type f -print0 | xargs -0 -P 16 -n 400 sh -c 'for f; do dd if="$f" iflag=nocache count=0 status=none; done' sh
    fincore --bytes "$1/eidnara/context/kernel/kernel.sqlite" 2>/dev/null | tail -1
}
R="$S/r/out/m50000"
evict "$R"
/usr/bin/time -f "m50000 cold 3 wall=%es maxrss=%MkB" env TMPDIR="$S" bun rootcheck.ts "$R" --json > "$S/cost-cold3.json" 2> "$S/cost-cold3.err"; tail -1 "$S/cost-cold3.err"
jq -c '{elapsed_ms: .summary.elapsed_ms, phases_ms: .summary.phases_ms, top: ([.results[] | select(.ms != null) | {rule, ms}] | sort_by(-.ms) | .[0:6])}' "$S/cost-cold3.json"
DOCTOR=U01,Q03,Q05,D01,S01,S03,S04,Q01,Q02,K07
evict "$R"
/usr/bin/time -f "m50000 doctor-ten cold wall=%es maxrss=%MkB" env TMPDIR="$S" bun rootcheck.ts "$R" --json --no-hash --only=$DOCTOR > "$S/cost-doc-cold.json" 2> "$S/cost-doc-cold.err"; tail -1 "$S/cost-doc-cold.err"
jq -c '{elapsed_ms: .summary.elapsed_ms, phases_ms: .summary.phases_ms, rules: (.results|length)}' "$S/cost-doc-cold.json"
for i in 1 2; do
    /usr/bin/time -f "m50000 doctor-ten warm $i wall=%es maxrss=%MkB" env TMPDIR="$S" bun rootcheck.ts "$R" --json --no-hash --only=$DOCTOR > "$S/cost-doc-warm.json" 2> "$S/cost-doc-warm.err"; tail -1 "$S/cost-doc-warm.err"
done
jq -c '{elapsed_ms: .summary.elapsed_ms, phases_ms: .summary.phases_ms, rules: (.results|length)}' "$S/cost-doc-warm.json"
echo COLD-SPLIT-DONE
