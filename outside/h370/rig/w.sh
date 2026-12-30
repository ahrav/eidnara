# w.sh, sourced (seat h370): act <id> <shell: a|b> <what the person means> <the line as typed>
# `host` in the line is the operator's shell function of the README's pinned-build block: eidnara-host under the data
# root of that shell. Each act is recorded with both streams, the exit status, `workspace show` of every workspace of
# both roots before and behind, and the rows of both roots' stores before and behind, compared.
S=/data/tsw/tmp/h370.YO45xI
LOG=${LOG:-$S/out/walk.log}
N=${N:-0}
act() {
  local id=$1 sh=$2 means=$3 line=$4
  local pre="host() { XDG_DATA_HOME=$S/$sh XDG_CONFIG_HOME=$S/cfg-$sh ${EH:-/data/tsw/checkout/packages/host-linux-x64-gnu/payload/bin/eidnara-host} \"\$@\"; }"
  local before=$($S/rig/census.sh)
  bun $S/rig/dump.ts $S/a $S/out/dumps/a-$id-before.jsonl > /dev/null; bun $S/rig/dump.ts $S/b $S/out/dumps/b-$id-before.jsonl > /dev/null
  env -i HOME=$S/home PATH=/usr/local/bin:/usr/bin:/bin TMPDIR=$S/t LANG=C.UTF-8 P=$S/p Q=$S/q C=$S/carry F=$S/far bash -c "$pre; cd $S/carry; $line" > $S/t/out.txt 2> $S/t/err.txt; local rc=$?
  bun $S/rig/dump.ts $S/a $S/out/dumps/a-$id-after.jsonl > /dev/null; bun $S/rig/dump.ts $S/b $S/out/dumps/b-$id-after.jsonl > /dev/null
  local after=$($S/rig/census.sh)
  local moved=""
  read -ra B <<< "$before"; read -ra A <<< "$after"
  for i in "${!B[@]}"; do [ "${B[$i]}" != "${A[$i]}" ] && moved="$moved ${B[$i]}->${A[$i]#*=}"; done
  {
    echo "## $id (shell of root $sh) [$(date -u +%H:%M:%S)]"
    echo "means: $means"
    echo "\$ $line"
    echo "stdout: $(cat $S/t/out.txt)"
    echo "stderr: $(cat $S/t/err.txt)"
    echo "exit: $rc"
    echo "show before: $before"
    echo "show after:  $after"
    echo "show moved:${moved:- nothing}"
    echo "rows of root a: $(bun $S/rig/cmp.ts $S/rig/names-a.json $S/out/dumps/a-$id-before.jsonl $S/out/dumps/a-$id-after.jsonl $S/out/dumps/a-$id.diff | tr '\n' '|')"
    echo "rows of root b: $(bun $S/rig/cmp.ts $S/rig/names-b.json $S/out/dumps/b-$id-before.jsonl $S/out/dumps/b-$id-after.jsonl $S/out/dumps/b-$id.diff | tr '\n' '|')"
    echo
  } | sed "s|$S|\$S|g" | tee -a $LOG
}
