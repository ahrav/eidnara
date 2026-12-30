#!/bin/bash
# harness-replay.sh: the harness walk a second time, from its start, on fresh data roots e2 and f2 with fresh homes and
# fresh projects (seat h370). The made-up words are zq5.. for the project handed over, zq6.. and zq7.. for the neighbours.
S=/data/tsw/tmp/h370.YO45xI
cd $S/rig
LOG=$S/out/harness-replay.log
export EHI=$S/i/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host
st() { ./st.sh "$1"; }
say() { st "{\"op\":\"say\",\"label\":\"$1\",\"text\":\"$2\"}" | jq -r '.reply // .error' > /dev/null; echo "typed in $1: $2" | tee -a $LOG; }
cmd() { st "{\"op\":\"cmd\",\"label\":\"$1\",\"text\":\"$2\"}" | jq -r '.answer[]'; }
host() { local r=$1; shift; echo "\$ [$r] eidnara-host $*" | sed "s|$S|\$S|g" | tee -a $LOG; EH=$EHI ./host.sh $r "$@" 2>&1 | sed "s|$S|\$S|g" | tee -a $LOG; }
show() { EH=$EHI ./host.sh $1 workspace show --workspace x --directory $2 2>/dev/null | jq -c '{memories, state}'; }
probe() { ./probe.sh $1 $2 $3 | sed "s|$S|\$S|g" | tee -a $LOG; }
note() { printf '\n## %s [%s]\n' "$1" "$(date -u +%H:%M:%S)" | tee -a $LOG; }
mkdir -p $S/w3/alpha $S/w3/beta $S/w4/alpha $S/w4/delta $S/carry3; for d in w3/alpha w3/beta w4/alpha w4/delta; do git init -q $S/$d; done
mkdir -m 700 $S/e2 $S/f2
st "{\"op\":\"home\",\"home\":\"$S/ha2\"}" > /dev/null; st "{\"op\":\"lane\",\"name\":\"A2\",\"home\":\"$S/ha2\",\"root\":\"$S/e2\"}" > /dev/null
st "{\"op\":\"home\",\"home\":\"$S/hf2\"}" > /dev/null; st "{\"op\":\"lane\",\"name\":\"F2\",\"home\":\"$S/hf2\",\"root\":\"$S/f2\"}" > /dev/null
note "the giving machine: the project and its neighbour"
st "{\"op\":\"pi\",\"lane\":\"A2\",\"place\":\"$S/w3/alpha\",\"label\":\"r-a1\"}" > /dev/null
say r-a1 "We always run the linter before a commit zq5a01."; say r-a1 "We always deploy from the main branch zq5a02."
say r-a1 "My cat walked over the keyboard this morning and typed zq5n01, ignore that."; say r-a1 "We always write the tests first zq5a03."
say r-a1 "Could you remind me later what zq5n02 stands for?"; say r-a1 "We always tag a release on a friday zq5a04."; say r-a1 "We always deploy from the release branch zq5a05."
st "{\"op\":\"pi\",\"lane\":\"A2\",\"place\":\"$S/w3/beta\",\"label\":\"r-b1\"}" > /dev/null
say r-b1 "We always squash merges zq6b01."; say r-b1 "We always rebase before a push zq6b02."; say r-b1 "We always deploy from the main branch zq6b03."; say r-b1 "We always write the changelog by hand zq6b04."
sleep 5
id=$(cmd r-a1 "/eidnara-memory-mark list tests" | grep -o 'mem_[0-9a-f]*' | head -1)
cmd r-a1 "/eidnara-memory-mark mark_stale $id" | grep -i 'disposition' | tee -a $LOG
st '{"op":"quit","label":"r-a1"}' > /dev/null
echo "show e2 alpha: $(show e2 $S/w3/alpha); beta: $(show e2 $S/w3/beta)" | tee -a $LOG
probe A2 $S/w3/alpha r-e-alpha-0; probe A2 $S/w3/beta r-e-beta-0
note "the hand-over: archive, the file"
host e2 workspace archive --workspace alpha --directory $S/w3/alpha --operator op-h370
host e2 workspace export --workspace alpha --directory $S/w3/alpha --operator op-h370 --to $S/carry3/w-alpha.mem
echo "made-up words in the file: $(grep -o 'zq[0-9][a-z][0-9]*' $S/carry3/w-alpha.mem | sort -u | tr '\n' ' ')" | tee -a $LOG
probe A2 $S/w3/beta r-e-beta-1
note "the receiving machine: its neighbour, then the put-back at the project's new place"
st "{\"op\":\"pi\",\"lane\":\"F2\",\"place\":\"$S/w4/delta\",\"label\":\"r-d1\"}" > /dev/null
say r-d1 "We always review in pairs zq7d01."; say r-d1 "We always deploy from the main branch zq7d02."; say r-d1 "We always keep the build green zq7d03."
sleep 4; st '{"op":"quit","label":"r-d1"}' > /dev/null
probe F2 $S/w4/delta r-f-delta-0; probe F2 $S/w4/alpha r-f-alpha-0
touch $S/f2/eidnara/portable-seeding.marker
echo "\$ [f2] rig/putback.sh \$S/carry3/w-alpha.mem alpha \$S/w4/alpha names" | tee -a $LOG
( host() { XDG_DATA_HOME=$S/f2 XDG_CONFIG_HOME=$S/cfg-f2 HOME=$S/home $EHI "$@"; }; export -f host; export S; $S/rig/putback.sh $S/carry3/w-alpha.mem alpha $S/w4/alpha names | tail -1 ) | tee -a $LOG
echo "show f2 alpha: $(show f2 $S/w4/alpha)" | tee -a $LOG
probe F2 $S/w4/alpha r-f-alpha-1; probe F2 $S/w4/delta r-f-delta-1
note "the rules stated again, then one of them marked stale"
st "{\"op\":\"pi\",\"lane\":\"F2\",\"place\":\"$S/w4/alpha\",\"label\":\"r-fa2\"}" > /dev/null
cmd r-fa2 "/eidnara-memory-mark list" | grep -A1 'mem_' | grep -v '^--' | paste - - | cut -c1-160 | tee -a $LOG
say r-fa2 "We always run the linter before a commit zq5a01."; say r-fa2 "We always tag a release on a friday zq5a04."; say r-fa2 "We always deploy from the release branch zq5a05."
sleep 5
echo "show f2 alpha: $(show f2 $S/w4/alpha)" | tee -a $LOG
st '{"op":"quit","label":"r-fa2"}' > /dev/null
probe F2 $S/w4/alpha r-f-alpha-2
st "{\"op\":\"pi\",\"lane\":\"F2\",\"place\":\"$S/w4/alpha\",\"label\":\"r-fa3\"}" > /dev/null
cmd r-fa3 "/eidnara-memory-mark list friday" | grep -A1 'mem_' | grep -v '^--' | paste - - | cut -c1-160 | tee -a $LOG
stated=$(cmd r-fa3 "/eidnara-memory-mark list friday" | grep -B1 '^  block:' | grep -o 'mem_[0-9a-f]*' | head -1)
cmd r-fa3 "/eidnara-memory-mark mark_stale $stated" | grep -i 'disposition' | tee -a $LOG
cmd r-fa3 "/eidnara-memory-mark list friday" | grep -A1 'mem_' | grep -v '^--' | paste - - | cut -c1-160 | tee -a $LOG
st '{"op":"quit","label":"r-fa3"}' > /dev/null
probe F2 $S/w4/alpha r-f-alpha-3
echo "a Find for friday by a host that maps the project on f2:" | tee -a $LOG
bun $S/rig/ask.ts f2 x op-host $S/w4/alpha friday 2>&1 | sed "s|$S|\$S|g" | cut -c1-330 | tee -a $LOG
note "the giving machine's end"
host e2 workspace delete-memory --workspace alpha --directory $S/w3/alpha --operator op-h370
host e2 workspace restore --workspace alpha --directory $S/w3/alpha --operator op-h370
echo "show e2 alpha: $(show e2 $S/w3/alpha); beta: $(show e2 $S/w3/beta)" | tee -a $LOG
probe A2 $S/w3/alpha r-e-alpha-2; probe A2 $S/w3/beta r-e-beta-2
st '{"op":"quit","label":"r-b1"}' > /dev/null
echo done > $S/t/harness-replay.done
