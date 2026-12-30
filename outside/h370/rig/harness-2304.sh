#!/bin/bash
# harness-2304.sh: the receiving side of the harness walk at the head of the open branch eid/eid-1/2304-workspace-import
# (960b51ea0), installed from its own five tarballs ($S/i2), with Pi 1.12.0 and the scripted model (seat h370): the file
# that the default branch's build wrote for the project (far/w-alpha.mem) is read in with `workspace import`, and the
# walk goes on as on the default branch. A replay of the seat's finding alone.
S=/data/tsw/tmp/h370.YO45xI
cd $S/rig
LOG=$S/out/harness-2304.log
export EH2=$S/i2/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host
st() { curl -s -m 320 -X POST --data-binary "$1" http://127.0.0.1:18501/; }
say() { st "{\"op\":\"say\",\"label\":\"$1\",\"text\":\"$2\"}" | jq -r '.reply // .error' > /dev/null; echo "typed in $1: $2" | tee -a $LOG; }
cmd() { st "{\"op\":\"cmd\",\"label\":\"$1\",\"text\":\"$2\"}" | jq -r '.answer[]'; }
host() { echo "\$ [h] eidnara-host $*" | sed "s|$S|\$S|g" | tee -a $LOG; EH=$EH2 ./host.sh h "$@" 2>&1 | sed "s|$S|\$S|g" | tee -a $LOG; }
show() { EH=$EH2 ./host.sh h workspace show --workspace x --directory $1 2>/dev/null | jq -c '{memories, state}'; }
probe() { # place tag
  local label=probe-$2
  st "{\"op\":\"pi\",\"lane\":\"H2\",\"place\":\"$1\",\"label\":\"$label\"}" > /dev/null
  st "{\"op\":\"say\",\"label\":\"$label\",\"text\":\"hello probe\"}" > /dev/null
  st "{\"op\":\"block\",\"lane\":\"H2\",\"cell\":\"$label\",\"i\":0,\"save\":\"$S/out/blocks/$label.block.txt\"}" > /dev/null
  st "{\"op\":\"quit\",\"label\":\"$label\"}" > /dev/null
  printf '%s: block of %s bytes, sha256 %s, made-up words: %s\n' "$label" "$(wc -c < $S/out/blocks/$label.block.txt)" "$(sha256sum < $S/out/blocks/$label.block.txt | cut -c1-16)" "$(grep -o 'zq[0-9][a-z][0-9]*' $S/out/blocks/$label.block.txt | sort -u | tr '\n' ' ')" | tee -a $LOG
}
note() { printf '\n## %s [%s]\n' "$1" "$(date -u +%H:%M:%S)" | tee -a $LOG; }
mkdir -p $S/w5/alpha $S/w5/delta; git init -q $S/w5/alpha; git init -q $S/w5/delta; mkdir -m 700 $S/h
st "{\"op\":\"home\",\"home\":\"$S/hh\"}" > /dev/null; st "{\"op\":\"lane\",\"name\":\"H2\",\"home\":\"$S/hh\",\"root\":\"$S/h\"}" > /dev/null
note "the receiving machine at 960b51ea0: its neighbour"
st "{\"op\":\"pi\",\"lane\":\"H2\",\"place\":\"$S/w5/delta\",\"label\":\"i-d1\"}" | jq -c '{opened, error}' | tee -a $LOG
say i-d1 "We always review in pairs zq8d01."; say i-d1 "We always deploy from the main branch zq8d02."; say i-d1 "We always keep the build green zq8d03."
sleep 4; st '{"op":"quit","label":"i-d1"}' > /dev/null
echo "eidnara-host --version: $($EH2 --version | tr '\n' ' ')" | tee -a $LOG
echo "show h delta: $(show $S/w5/delta); alpha: $(show $S/w5/alpha)" | tee -a $LOG
probe $S/w5/delta i-delta-0; probe $S/w5/alpha i-alpha-0
note "the file read in at the project's new place"
host workspace import --workspace alpha --directory $S/w5/alpha --operator op-h370 --from $S/far/w-alpha.mem
echo "show h alpha: $(show $S/w5/alpha)" | tee -a $LOG
probe $S/w5/alpha i-alpha-1; probe $S/w5/delta i-delta-1
note "the rules stated again, then one of them marked stale"
st "{\"op\":\"pi\",\"lane\":\"H2\",\"place\":\"$S/w5/alpha\",\"label\":\"i-a2\"}" > /dev/null
cmd i-a2 "/eidnara-memory-mark list" | grep -A1 'mem_' | grep -v '^--' | paste - - | cut -c1-160 | tee -a $LOG
say i-a2 "We always run the linter before a commit zq1a01."; say i-a2 "We always tag a release on a friday zq1a04."; say i-a2 "We always deploy from the release branch zq1a05."
sleep 5
echo "show h alpha: $(show $S/w5/alpha)" | tee -a $LOG
st '{"op":"quit","label":"i-a2"}' > /dev/null
probe $S/w5/alpha i-alpha-2
st "{\"op\":\"pi\",\"lane\":\"H2\",\"place\":\"$S/w5/alpha\",\"label\":\"i-a3\"}" > /dev/null
cmd i-a3 "/eidnara-memory-mark list friday" | grep -A1 'mem_' | grep -v '^--' | paste - - | cut -c1-160 | tee -a $LOG
stated=$(cmd i-a3 "/eidnara-memory-mark list friday" | grep -B1 '^  block:' | grep -o 'mem_[0-9a-f]*' | head -1)
[ -n "$stated" ] && cmd i-a3 "/eidnara-memory-mark mark_stale $stated" | grep -i 'disposition' | tee -a $LOG
cmd i-a3 "/eidnara-memory-mark list friday" | grep -A1 'mem_' | grep -v '^--' | paste - - | cut -c1-160 | tee -a $LOG
st '{"op":"quit","label":"i-a3"}' > /dev/null
probe $S/w5/alpha i-alpha-3; probe $S/w5/delta i-delta-2
echo "a Find for friday by a host that maps the project on root h:" | tee -a $LOG
EH=$EH2 bun $S/rig/ask.ts h x op-host $S/w5/alpha friday 2>&1 | sed "s|$S|\$S|g" | cut -c1-330 | tee -a $LOG
echo done > $S/t/harness-2304.done
