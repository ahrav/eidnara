#!/bin/bash
# reach.sh: the prototype's list for a memory kept for one person and for a corrected memory, on data root b under the
# prototype's daemon and program (seat h407). The seeding statements are the README's, with `author` and `own`, and a
# `correct`.
S=/data/tsw/tmp/h407.idhBxC
export ROOT=b OUT=$S/out2 LOG=$S/out2/reach.log EH=$S/proto-payload/payload/bin/eidnara-host
T=$S/rig/t.sh; W="host workspace"
mem() { echo "{\"category\":\"FACT\",\"summary\":\"zq$1 the harbor of $1 opens\",\"rationale\":\"\",\"source_kind\":\"assistant\",\"lineage\":\"eidnara_memory\"}"; }
seed() { $S/rig/host.sh b gateway --seed "$1" 2>&1; }
own=$(seed "{\"workspace\":\"w-own\",\"existing_project\":false,\"author\":\"alice\",\"own\":true,\"write\":{\"put\":{\"name\":\"own-1\",\"memory\":$(mem own1)}}}")
echo "seeded own: $own" | tee -a $LOG
all=$(seed "{\"workspace\":\"w-own\",\"existing_project\":false,\"write\":{\"put\":{\"name\":\"all-1\",\"memory\":$(mem all1)}}}")
echo "seeded for all: $all" | tee -a $LOG
key=$(echo "$own" | grep -o 'mem_[0-9a-f]*')
$T P01 "prototype" "$W show --workspace w-own"
$T P02 "prototype" "$W erase-record --workspace w-own --key $key --operator opr-pat"
$T P03 "prototype" "$W show --workspace w-own"
$T P04 "prototype" "$W erase-record --workspace w-own --key $key --operator opr-pat --principal alice"
$T P05 "prototype" "$W show --workspace w-own"
first=$(seed "{\"workspace\":\"w-rev\",\"existing_project\":false,\"write\":{\"put\":{\"name\":\"rev-1\",\"memory\":$(mem rev1)}}}")
echo "seeded: $first" | tee -a $LOG
k=$(echo "$first" | grep -o 'mem_[0-9a-f]*')
second=$(seed "{\"workspace\":\"w-rev\",\"existing_project\":false,\"write\":{\"correct\":{\"predecessor\":{\"object_id\":\"$k\",\"revision\":1},\"memory\":$(mem rev2)}}}")
echo "corrected: $second" | tee -a $LOG
$T P06 "prototype" "$W show --workspace w-rev"
$T P07 "prototype" "$W delete-memory --workspace w-rev --operator opr-quin"
$T P08 "prototype" "$W show --workspace w-rev"
