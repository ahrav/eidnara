#!/bin/bash
# world.sh <giving root> <receiving root> <tag>: the seat h482's two data roots before the hand-over.
# Every memory is written by the README's seeding statement. A sentence is "<marker><nn> <the same words in every workspace>",
# so two workspaces are look-alikes (equal names, equal words) and each row still says whose it is.
S=/data/tsw/tmp/h482.IDlIqV
A=$1; B=$2; TAG=${3:-w1}
REC=$S/out/world-$TAG.log; : > $REC
words=(x "the harbor opens at six" "deploys go out on Tuesdays" "the staging database is named heron" "tests run with the flag --locked" "the release notes are written by Ines" "the cache lives under var/cache" "use tabs in the Makefile" "the API answers in UTC" "invoices are sent on the first" "the old endpoint is switched off" "backups are kept ninety days" "the on-call phone is in the blue folder")
put() { # root ws name marker n extra dir
  local out; out=$($S/rig/put.sh "$1" "$2" "$3" "$4$(printf %02d $5) ${words[$5]}" "$6" "$7" 2>&1); echo "put $1 ${7:+dir:}$2 $3 [$6]: $out" >> $REC; echo "$out"
}
# --- the giving root: the host's workspace alpha (the one to hand over)
for n in 1 2 3 4 5 6 7 8; do put $A alpha m0$n zqTa $n > /dev/null; done
c=$(put $A alpha m09 zqTa 9); oid=$(echo "$c" | jq -r .object_id); rev=$(echo "$c" | jq -r .revision)
out=$($S/rig/st.sh $A "{\"workspace\":\"alpha\",\"existing_project\":false,\"write\":{\"correct\":{\"predecessor\":{\"object_id\":\"$oid\",\"revision\":$rev},\"memory\":{\"category\":\"FACT\",\"summary\":\"zqTa09c invoices are sent on the fifteenth\",\"rationale\":\"\",\"source_kind\":\"assistant\",\"lineage\":\"eidnara_memory\"}}}}" 2>&1); echo "correct $A alpha m09: $out" >> $REC
r=$(put $A alpha m10 zqTa 10); oid=$(echo "$r" | jq -r .object_id); rev=$(echo "$r" | jq -r .revision)
out=$($S/rig/st.sh $A "{\"workspace\":\"alpha\",\"existing_project\":false,\"write\":{\"retire\":{\"memory\":{\"object_id\":\"$oid\",\"revision\":$rev}}}}" 2>&1); echo "retire $A alpha m10: $out" >> $REC
put $A alpha p01 zqTa 11 '"author":"ana","own":true' > /dev/null
put $A alpha p02 zqTa 12 '"author":"ana","own":true' > /dev/null
put $A alpha p03 zqTaBen 12 '"author":"ben","own":true' > /dev/null
put $A alpha w01 zqTaW 1 '"author":"ana","own":false' > /dev/null
# --- the giving root: the neighbours: beta (equal names, equal words), Alpha (a look-alike id)
for n in 1 2 3 4 5 6 7 8; do put $A beta m0$n zqNa $n > /dev/null; done
put $A beta p01 zqNa 11 '"author":"ana","own":true' > /dev/null
for n in 1 2 3; do put $A Alpha m0$n zqLa $n > /dev/null; done
# --- the giving root: a project that a harness would work in, and its neighbour
mkdir -p $S/p-$TAG/proj/.git $S/p-$TAG/proj2/.git
for n in 1 2 3 4 5 6; do put $A any m0$n zqPa $n "" $S/p-$TAG/proj > /dev/null; done
put $A any p01 zqPa 11 '"author":"ana","own":true' $S/p-$TAG/proj > /dev/null
for n in 1 2 3 4 5 6; do put $A any m0$n zqQa $n "" $S/p-$TAG/proj2 > /dev/null; done
# --- the receiving root: another organization's own alpha (equal id, equal names, equal words), gamma, and two projects
for n in ${RECV_NAMES:-1 2 3 4 5 6 7 8}; do put $B alpha m0$n zqNb $n > /dev/null; done
put $B alpha p01 zqNb 11 '"author":"ana","own":true' > /dev/null
for n in 1 2 3 4; do put $B gamma m0$n zqGb $n > /dev/null; done
mkdir -p $S/q-$TAG/proj/.git $S/q-$TAG/proj2/.git
for n in 1 2; do put $B any m0$n zqRb $n "" $S/q-$TAG/proj2 > /dev/null; done
grep -c . $REC; grep -v -c 'object_id' $REC
