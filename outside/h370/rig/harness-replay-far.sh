#!/bin/bash
# harness-replay-far.sh: the far side of the second harness pass once more (seat h370). In harness-replay.sh the
# put-back's shell function lost the path of eidnara-host (4 statements, 0 answered), so that pass stated the rules on
# a project that held nothing. Here the same file is put back at a fresh place of root f2, $S/w4/alpha2, and the pass
# goes on from there.
S=/data/tsw/tmp/h370.YO45xI
cd $S/rig
LOG=$S/out/harness-replay.log
export EHI=$S/i/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host
st() { ./st.sh "$1"; }
say() { st "{\"op\":\"say\",\"label\":\"$1\",\"text\":\"$2\"}" | jq -r '.reply // .error' > /dev/null; echo "typed in $1: $2" | tee -a $LOG; }
cmd() { st "{\"op\":\"cmd\",\"label\":\"$1\",\"text\":\"$2\"}" | jq -r '.answer[]'; }
show() { EH=$EHI ./host.sh $1 workspace show --workspace x --directory $2 2>/dev/null | jq -c '{memories, state}'; }
probe() { ./probe.sh $1 $2 $3 | sed "s|$S|\$S|g" | tee -a $LOG; }
note() { printf '\n## %s [%s]\n' "$1" "$(date -u +%H:%M:%S)" | tee -a $LOG; }
mkdir -p $S/w4/alpha2; git init -q $S/w4/alpha2
note "the far side once more, at a fresh place of root f2 (the first put-back of this pass sent 4 statements and none was answered: the rig's shell function had lost the program's path)"
probe F2 $S/w4/alpha2 r-f-alpha2-0
echo "\$ [f2] rig/putback.sh \$S/carry3/w-alpha.mem alpha \$S/w4/alpha2 names" | tee -a $LOG
( host() { XDG_DATA_HOME=$S/f2 XDG_CONFIG_HOME=$S/cfg-f2 HOME=$S/home $EHI "$@"; }; export -f host; export S; $S/rig/putback.sh $S/carry3/w-alpha.mem alpha $S/w4/alpha2 names | tail -1 ) | tee -a $LOG
echo "show f2 alpha2: $(show f2 $S/w4/alpha2)" | tee -a $LOG
probe F2 $S/w4/alpha2 r-f-alpha2-1; probe F2 $S/w4/delta r-f-delta-2
st "{\"op\":\"pi\",\"lane\":\"F2\",\"place\":\"$S/w4/alpha2\",\"label\":\"r-fb2\"}" > /dev/null
cmd r-fb2 "/eidnara-memory-mark list" | grep -A1 'mem_' | grep -v '^--' | paste - - | cut -c1-160 | tee -a $LOG
say r-fb2 "We always run the linter before a commit zq5a01."; say r-fb2 "We always tag a release on a friday zq5a04."; say r-fb2 "We always deploy from the release branch zq5a05."
sleep 5
echo "show f2 alpha2: $(show f2 $S/w4/alpha2)" | tee -a $LOG
st '{"op":"quit","label":"r-fb2"}' > /dev/null
probe F2 $S/w4/alpha2 r-f-alpha2-2
st "{\"op\":\"pi\",\"lane\":\"F2\",\"place\":\"$S/w4/alpha2\",\"label\":\"r-fb3\"}" > /dev/null
cmd r-fb3 "/eidnara-memory-mark list friday" | grep -A1 'mem_' | grep -v '^--' | paste - - | cut -c1-160 | tee -a $LOG
stated=$(cmd r-fb3 "/eidnara-memory-mark list friday" | grep -B1 '^  block:' | grep -o 'mem_[0-9a-f]*' | head -1)
cmd r-fb3 "/eidnara-memory-mark mark_stale $stated" | grep -i 'disposition' | tee -a $LOG
cmd r-fb3 "/eidnara-memory-mark list friday" | grep -A1 'mem_' | grep -v '^--' | paste - - | cut -c1-160 | tee -a $LOG
st '{"op":"quit","label":"r-fb3"}' > /dev/null
probe F2 $S/w4/alpha2 r-f-alpha2-3
echo "a Find for friday by a host that maps the project on f2:" | tee -a $LOG
bun $S/rig/ask.ts f2 x op-host $S/w4/alpha2 friday 2>&1 | sed "s|$S|\$S|g" | cut -c1-330 | tee -a $LOG
echo done > $S/t/harness-replay-far.done
