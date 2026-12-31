#!/bin/bash
# walk.sh <root> <out dir>: the whole walk of the operator's counting lines once more on a fresh data root (seat h439):
# the same seeds, the same events in the same order, one look behind each. It starts and stops the root's daemon.
S=$(cat ~/research/outside/scratch-path.txt)
R=$1; O=$2; mkdir -p $S/$R $S/cfg-$R $O $S/p2/proj $S/p2/moved $S/x2; chmod 700 $S/$R
export ROOT=$R LOG=$O/acts.log LOOKS=$O/looks.log SEEDLOG=$O/seed.log
T=$S/rig/t.sh; L=$S/rig/look.sh; W="host workspace"
(cd $S/p2/proj && git init -q . 2>/dev/null)
id() { grep " $1 put $2 " $O/seed.log | grep -o 'mem_[0-9a-f]*' | head -1; }
$T S02 "eidnara daemon start | head -1"; sleep 2
for i in 1 2 3; do $S/rig/seed.sh $R w-plain - put plain-$i FACT "zqplain$i the harbor of plain opens at $i"; done
for i in 1 2; do $S/rig/seed.sh $R w-corr - put corr-$i FACT "zqcorr$i the harbor of corr opens at $i"; done
for w in ret erase del arch; do for i in 1 2 3; do $S/rig/seed.sh $R w-$w - put $w-$i FACT "zq$w$i the harbor of $w opens at $i"; done; done
for i in 1 2 3; do $S/rig/seed.sh $R any $S/p2/proj put proj-$i FACT "zqproj$i the harbor of proj opens at $i"; done
for i in 1 2; do $S/rig/seed.sh $R any $S/p2/moved put moved-$i FACT "zqmoved$i the harbor of moved opens at $i"; done
$L "L01 baseline: eight places seeded" w-plain:- w-corr:- w-ret:- w-erase:- w-del:- w-arch:- any:$S/p2/proj any:$S/p2/moved
$T L01 "eidnara projects"
$S/rig/seed.sh $R w-corr - correct $(id w-corr corr-1) 1 FACT "zqcorr1b the harbor of corr opens at 11, corrected once"
c1=$(tail -1 $O/seed.log | grep -o '{.*}'); $S/rig/seed.sh $R w-corr - correct $(echo "$c1" | jq -r .object_id) $(echo "$c1" | jq -r .revision) FACT "zqcorr1c the harbor of corr opens at 111, corrected twice"
$L "L02 behind two corrections of corr-1 in w-corr" w-corr:-
$S/rig/seed.sh $R w-ret - retire $(id w-ret ret-2) 1
$L "L03 behind the retirement of ret-2 in w-ret" w-ret:-
soon=$(( $(date +%s) * 1000 + 40000 )); echo "soon=$soon $(date -u +%H:%M:%SZ)" > $O/expiry.log
$S/rig/seed.sh $R w-exp - put exp-fact FACT "zqexp1 the harbor of exp opens at 1"
$S/rig/seed.sh $R w-exp - put exp-old REJECTED_APPROACH "Trigger: zqexp2 the harbor gate is stuck\\nRejected strategy: force the harbor gate\\nRejection reason: it bent the hinge\\nExpires at: 1700000000000"
$S/rig/seed.sh $R w-exp - put exp-soon REJECTED_APPROACH "Trigger: zqexp3 the harbor crane is slow\\nRejected strategy: overload the harbor crane\\nRejection reason: it tripped the fuse\\nExpires at: $soon"
$S/rig/seed.sh $R w-exp - put exp-never REJECTED_APPROACH "Trigger: zqexp4 the harbor light is dim\\nRejected strategy: rewire the harbor light\\nRejection reason: it blew the lamp"
$L "L04 w-exp seeded: a fact, an approach that expired in 2023, one that expires 40 s ahead, one with no expiry" w-exp:-
$T E04 "$W erase-record --workspace w-erase --key $(id w-erase erase-2) --operator opr-h439"
$L "L05 behind the erase of erase-2 in w-erase" w-erase:-
$T E05 "$W delete-memory --workspace w-del --operator opr-h439"
$L "L06 behind the delete of w-del's memory" w-del:-
$T E06 "$W archive --workspace w-arch --operator opr-h439"
$L "L07 behind the archive of w-arch" w-arch:-
$T E07 "$W archive --workspace w-never --operator opr-h439"
$L "L08 behind the archive of w-never, an id under which nothing was ever stored" w-never:-
for w in arch exp ret; do
  $T E08-$w "$W archive --workspace w-$w --operator opr-h439 >/dev/null 2>&1; $W export --workspace w-$w --operator opr-h439 --to $S/x2/w-$w.mem; grep -a -o '\"state\":\"[a-z]*\"' $S/x2/w-$w.mem | sort | uniq -c | tr '\n' ' '"
done
$T E08-restore "$W restore --workspace w-exp --operator opr-h439; $W restore --workspace w-ret --operator opr-h439"
sleep 45
$L "L09 w-exp behind the expiry of exp-soon" w-exp:-
$S/rig/seed.sh $R w-own - put own-1 FACT "zqown1 the harbor of own opens at 1"
$S/rig/seed.sh $R w-own - put own-2 FACT "zqown2 the harbor of own opens at 2 for ann alone" ',"author":"ann","own":true'
$S/rig/seed.sh $R w-own - put own-3 FACT "zqown3 the harbor of own opens at 3 for ann alone" ',"author":"ann","own":true'
$S/rig/seed.sh $R w-own - put own-4 FACT "zqown4 the harbor of own opens at 4 for bob alone" ',"author":"bob","own":true'
$L "L10 w-own seeded: one memory of the whole workspace, two kept for ann, one kept for bob" w-own:-
mv $S/p2/moved $S/p2/moved2
$L "L11 behind mv of the project directory p2/moved to p2/moved2" any:$S/p2/moved2
$T E13 "$W show --workspace any --directory $S/p2/moved; echo rc=\$?"
$T E22 "$W erase-record --workspace w-corr --key $(grep ' w-corr correct ' $O/seed.log | head -1 | grep -o 'mem_[0-9a-f]*' | tail -1) --operator opr-h439"
$L "L12 behind the erase of corr-1 by the id of its first correction (three revisions)" w-corr:-
$T L13 "eidnara projects"
$T S99 "eidnara daemon stop | head -1"
