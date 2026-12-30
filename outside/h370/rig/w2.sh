# w2.sh, sourced (seat h370): the replay at the head of the open branch eid/eid-1/2304-workspace-import (960b51ea0).
# ract <id> <what the person means> <the line as typed>: `host` is that build's eidnara-host under the data root d,
# which a daemon of the same build serves. The record has both streams, the exit status, `workspace show` of every
# workspace of root d before and behind, and the rows of root d's stores before and behind, compared.
S=/data/tsw/tmp/h370.YO45xI
EH2=$S/wt2304/packages/host-linux-x64-gnu/payload/bin/eidnara-host
LOG2=$S/out/replay-2304.log
census2() {
  local w line
  for w in alpha gamma alpha-from-a alpha-named alpha-copy big beta empty; do
    line=$(EH=$EH2 $S/rig/host.sh d workspace show --workspace $w 2>/dev/null)
    printf 'd:%s=%s/%s%s ' "$w" "$(jq -r '.memories // "?"' <<< "$line")" "$(jq -r '.kept_for_one_person // "?"' <<< "$line")" "$(jq -r '.state // "?"' <<< "$line" | cut -c1)"
  done
  line=$(EH=$EH2 $S/rig/host.sh d workspace show --workspace alpha --directory $S/q/alpha 2>/dev/null)
  printf 'd:Q/alpha=%s/%s%s\n' "$(jq -r '.memories // "?"' <<< "$line")" "$(jq -r '.kept_for_one_person // "?"' <<< "$line")" "$(jq -r '.state // "?"' <<< "$line" | cut -c1)"
}
ract() {
  local id=$1 means=$2 line=$3
  local pre="host() { XDG_DATA_HOME=$S/d XDG_CONFIG_HOME=$S/cfg-d $EH2 \"\$@\"; }"
  local before=$(census2)
  bun $S/rig/dump.ts $S/d $S/out/dumps/d-$id-before.jsonl > /dev/null
  env -i HOME=$S/home PATH=/usr/local/bin:/usr/bin:/bin TMPDIR=$S/t LANG=C.UTF-8 P=$S/p Q=$S/q C=$S/carry F=$S/far bash -c "$pre; cd $S/far; $line" > $S/t/out.txt 2> $S/t/err.txt; local rc=$?
  bun $S/rig/dump.ts $S/d $S/out/dumps/d-$id-after.jsonl > /dev/null
  local after=$(census2)
  local moved=""
  read -ra B <<< "$before"; read -ra A <<< "$after"
  for i in "${!B[@]}"; do [ "${B[$i]}" != "${A[$i]}" ] && moved="$moved ${B[$i]}->${A[$i]#*=}"; done
  {
    echo "## $id (root d, the build of 960b51ea0) [$(date -u +%H:%M:%S)]"
    echo "means: $means"
    echo "\$ $line"
    echo "stdout: $(cat $S/t/out.txt)"
    echo "stderr: $(cat $S/t/err.txt)"
    echo "exit: $rc"
    echo "show before: $before"
    echo "show after:  $after"
    echo "show moved:${moved:- nothing}"
    echo "rows of root d: $(bun $S/rig/cmp.ts $S/rig/names-d.json $S/out/dumps/d-$id-before.jsonl $S/out/dumps/d-$id-after.jsonl $S/out/dumps/d-$id.diff | tr '\n' '|')"
    echo
  } | sed "s|$S|\$S|g" | tee -a $LOG2
}
