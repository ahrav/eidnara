#!/bin/bash
# both.sh <giving> <receiving> <log>: the case of the finding "a refused import names no memory", on two data roots that
# no line was typed under: four memories handed over, the fourth corrected on both roots in other words, one new memory
# on the giving root, and the second file read in. With EH set, every line is of that build (the prototype's).
S=/data/tsw/tmp/h482.IDlIqV
G=$1; R=$2; export LOG=$3
T=$S/rig/t.sh; C=$S/carry-both-$G; mkdir -p $C
for n in 1 2 3 4; do $S/rig/put.sh $G alpha m0$n "zqB${G}0$n a memory of the first week, number $n" > $C/put-$n.txt 2>&1; done
m04=$(jq -r .object_id $C/put-4.txt)
NOTE="archive" $T $G workspace archive --workspace alpha --operator op-h482 > /dev/null 2>&1
NOTE="export the first file" $T $G workspace export --workspace alpha --operator op-h482 --to $C/one.mem > /dev/null 2>&1
NOTE="import the first file" $T $R workspace import --workspace alpha --operator op-h482 --from $C/one.mem > /dev/null 2>&1
correct() { $S/rig/st.sh $1 "{\"workspace\":\"alpha\",\"existing_project\":false,\"write\":{\"correct\":{\"predecessor\":{\"object_id\":\"$m04\",\"revision\":1},\"memory\":{\"category\":\"FACT\",\"summary\":\"$2\",\"rationale\":\"\",\"source_kind\":\"assistant\",\"lineage\":\"eidnara_memory\"}}}}"; }
correct $R "zqB${R}04c the fourth memory as the receiving root corrected it" > $C/correct-r.txt 2>&1
NOTE="restore the giving root" $T $G workspace restore --workspace alpha --operator op-h482 > /dev/null 2>&1
correct $G "zqB${G}04c the fourth memory as the giving root corrected it" > $C/correct-g.txt 2>&1
$S/rig/put.sh $G alpha m05 "zqB${G}05 a memory of the second week" > $C/put-5.txt 2>&1
NOTE="archive again" $T $G workspace archive --workspace alpha --operator op-h482 > /dev/null 2>&1
NOTE="export the second file" $T $G workspace export --workspace alpha --operator op-h482 --to $C/two.mem > /dev/null 2>&1
NOTE="the second file, where both roots corrected the fourth memory" $T $R workspace import --workspace alpha --operator op-h482 --from $C/two.mem
NOTE="show the receiving root" $T $R workspace show --workspace alpha > /dev/null 2>&1
corr=$(jq -r .object_id $C/correct-g.txt)
printf 'the correction that both roots hold is %s; in the second file it stands at line %s of %s\n' "$corr" "$(grep -n "\"object_id\":\"$corr\"" $C/two.mem | cut -d: -f1)" "$(wc -l < $C/two.mem)" | tee -a $LOG
