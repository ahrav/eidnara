#!/bin/bash
# replay2.sh <giving> <receiving>: two cases of the seat h482 a second time, on data roots that no line was typed under:
# a writer whom no line counts (the author of a memory for all), and the way back to a giving root that kept its memory.
S=/data/tsw/tmp/h482.IDlIqV
G=$1; R=$2; export LOG=$S/out/replay2.log
T=$S/rig/t.sh; C=$S/carry-r2; mkdir -p $C
for r in $G $R; do mkdir -m 700 $S/$r; $S/rig/cli.sh $r daemon start < /dev/null > /dev/null 2>&1; done
# --- a writer whom no line counts
$S/rig/put.sh $G auth x1 "zqAv01 a memory that nobody is named for" > /dev/null 2>&1
$S/rig/put.sh $G auth x2 "zqAv02 a memory kept for ana" '"author":"ana","own":true' > /dev/null 2>&1
$S/rig/put.sh $G auth x3 "zqAv03 a memory that carl wrote for all" '"author":"carl","own":false' > $C/x3.txt 2>&1
x3=$(jq -r .object_id $C/x3.txt)
printf 'auth, before: the Read of x3 on the giving root: %s\n' "$(cd $S && bun rig/ask.ts $G auth ana - - $x3:1 | tail -1 | grep -o '{"source_kind.*')" >> $LOG
NOTE="auth: show" $T $G workspace show --workspace auth > /dev/null
NOTE="auth: archive" $T $G workspace archive --workspace auth --operator op-h482 > /dev/null 2>&1
NOTE="auth: export" $T $G workspace export --workspace auth --operator op-h482 --to $C/auth.mem > /dev/null 2>&1
NOTE="auth: the first import names the one person whom the lines count" $T $R workspace import --workspace auth --operator op-h482 --from $C/auth.mem --principal ana=anna > /dev/null 2>&1
printf 'auth, behind the first import: the Read of x3 on the receiving root: %s\n' "$(cd $S && bun rig/ask.ts $R auth anna - - $x3:1 | tail -1 | grep -o '{"source_kind.*')" >> $LOG
NOTE="auth: a later import that names carl too" $T $R workspace import --workspace auth --operator op-h482 --from $C/auth.mem --principal ana=anna --principal carl=carl > /dev/null 2>&1
printf 'auth, behind the later import: the Read of x3 on the receiving root: %s\n' "$(cd $S && bun rig/ask.ts $R auth anna - - $x3:1 | tail -1 | grep -o '{"source_kind.*')" >> $LOG
# --- the way back to a giving root that kept its memory
for n in 1 2 3; do $S/rig/put.sh $G keep k$n "zqKp0$n a memory of the workspace that comes back, number $n" > $C/k$n.txt 2>&1; done
k2=$(jq -r .object_id $C/k2.txt)
NOTE="keep: archive" $T $G workspace archive --workspace keep --operator op-h482 > /dev/null 2>&1
NOTE="keep: export" $T $G workspace export --workspace keep --operator op-h482 --to $C/keep.mem > /dev/null 2>&1
NOTE="keep: import on the receiving root" $T $R workspace import --workspace keep --operator op-h482 --from $C/keep.mem > /dev/null 2>&1
$S/rig/st.sh $R "{\"workspace\":\"keep\",\"existing_project\":false,\"write\":{\"correct\":{\"predecessor\":{\"object_id\":\"$k2\",\"revision\":1},\"memory\":{\"category\":\"FACT\",\"summary\":\"zqKp02c the second memory as the receiving root corrected it\",\"rationale\":\"\",\"source_kind\":\"assistant\",\"lineage\":\"eidnara_memory\"}}}}" > $C/corr.txt 2>&1
$S/rig/put.sh $R keep k4 "zqKp04 a memory that the receiving root added" > /dev/null 2>&1
NOTE="keep: the receiving root archives" $T $R workspace archive --workspace keep --operator op-h482 > /dev/null 2>&1
NOTE="keep: the receiving root exports" $T $R workspace export --workspace keep --operator op-h482 --to $C/keep-back.mem > /dev/null 2>&1
NOTE="keep: the way back while the giving root is archived" $T $G workspace import --workspace keep --operator op-h482 --from $C/keep-back.mem > /dev/null 2>&1
NOTE="keep: the giving root restores" $T $G workspace restore --workspace keep --operator op-h482 > /dev/null 2>&1
NOTE="keep: the way back behind the restore" $T $G workspace import --workspace keep --operator op-h482 --from $C/keep-back.mem > /dev/null 2>&1
NOTE="keep: show the giving root" $T $G workspace show --workspace keep > /dev/null
printf 'keep, behind the way back: the giving root finds: %s\n' "$(cd $S && bun rig/ask.ts $G keep - - zqKp | grep -o 'zqKp0[0-9a-z]* [^|]*' | tr '\n' ';')" >> $LOG
echo "replay2: $(grep -c '^### R' $LOG) records"
