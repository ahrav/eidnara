# w3.sh, sourced (seat h370): the hand-over of a project that a harness works in. gact <id> <shell: e|f> <what the
# person means> <the line as typed>. Root e is the data root of the person's installed product (Pi 1.12.0, a scripted
# model), with the projects $W/alpha and $W/beta; root f is the data root of the machine that receives, with the project
# at $W2/alpha and a neighbour $W2/delta. `host` is the installed product's eidnara-host under that root.
S=/data/tsw/tmp/h370.YO45xI
LOG3=$S/out/harness-walk.log
EHI=$S/i/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host
census3() {
  local r d line
  for r in e:w/alpha e:w/beta f:w2/alpha f:w2/delta f:w/alpha; do
    d=${r#*:}; line=$(EH=$EHI $S/rig/host.sh ${r%%:*} workspace show --workspace x --directory $S/$d 2>/dev/null)
    printf '%s=%s/%s%s ' "$r" "$(jq -r '.memories // "?"' <<< "$line" 2>/dev/null)" "$(jq -r '.kept_for_one_person // "?"' <<< "$line" 2>/dev/null)" "$(jq -r '.state // "?"' <<< "$line" 2>/dev/null | cut -c1)"
  done; echo
}
gact() {
  local id=$1 sh=$2 means=$3 line=$4
  local pre="host() { XDG_DATA_HOME=$S/$sh XDG_CONFIG_HOME=$S/cfg-$sh $EHI \"\$@\"; }"
  local before=$(census3)
  bun $S/rig/dump.ts $S/e $S/out/dumps/e-$id-before.jsonl > /dev/null; [ -d $S/f/eidnara ] && bun $S/rig/dump.ts $S/f $S/out/dumps/f-$id-before.jsonl > /dev/null
  env -i HOME=$S/home PATH=/usr/local/bin:/usr/bin:/bin TMPDIR=$S/t LANG=C.UTF-8 W=$S/w W2=$S/w2 C=$S/carry F=$S/far bash -c "$pre; cd $S/carry; $line" > $S/t/out.txt 2> $S/t/err.txt; local rc=$?
  bun $S/rig/dump.ts $S/e $S/out/dumps/e-$id-after.jsonl > /dev/null; [ -d $S/f/eidnara ] && bun $S/rig/dump.ts $S/f $S/out/dumps/f-$id-after.jsonl > /dev/null
  local after=$(census3)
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
    echo "rows of root e: $(bun $S/rig/cmp.ts $S/rig/names-e.json $S/out/dumps/e-$id-before.jsonl $S/out/dumps/e-$id-after.jsonl $S/out/dumps/e-$id.diff | tr '\n' '|')"
    [ -f $S/out/dumps/f-$id-before.jsonl ] && [ -f $S/rig/names-f.json ] && echo "rows of root f: $(bun $S/rig/cmp.ts $S/rig/names-f.json $S/out/dumps/f-$id-before.jsonl $S/out/dumps/f-$id-after.jsonl $S/out/dumps/f-$id.diff | tr '\n' '|')"
    echo
  } | sed "s|$S|\$S|g" | tee -a $LOG3
}
