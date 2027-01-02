#!/usr/bin/env bash
# h717: the time of one import with the tip's command and with the branch's, for files of 64, 256 and 1,000 persons
# (run 12's files), each into a workspace of root b that holds nothing, two runs each.
set -u
S=${H717_SCRATCH:?a scratch directory of your own}
TIP=${H717_PAYLOAD:?the directory of a built payload}/payload/bin/eidnara-host
BRANCH=${H717_CMD:?the command built from this branch}
run() {
    local bin=$1 id=$2 n=$3 file=$4 people t0 t1 line
    people=$(for i in $(seq 0 $((n - 1))); do printf -- '--principal person%d=person%d ' "$i" "$i"; done)
    t0=$(date +%s%N)
    # shellcheck disable=SC2086
    line=$(env -i PATH=/usr/bin:/bin HOME="$S/home" XDG_CONFIG_HOME="$S/cfg" XDG_DATA_HOME="$S/b" TMPDIR="$S/tmp" "$bin" workspace import --workspace "$id" --operator op-h717 --from "$file" $people 2>/dev/null)
    t1=$(date +%s%N)
    echo "$(((t1 - t0) / 1000000)) ms: $line"
}
for n in 64 256 1000; do
    file=$S/files/run12-team-$n.jsonl
    [ "$n" = 1000 ] && file=$S/files/run12-team-1000-x.jsonl
    for r in 1 2; do
        echo "tip, $n persons, run $r: $(run "$TIP" "t2-tip-$n-$r" "$n" "$file")"
        echo "branch, $n persons, run $r: $(run "$BRANCH" "t2-br-$n-$r" "$n" "$file")"
    done
done
