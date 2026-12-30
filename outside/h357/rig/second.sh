#!/bin/bash
# second.sh: the 97 records once more on fresh data roots of the same build, in the first pass's order (seat h357).
# The first pass's roots are removed here; its records stand in out/slips.log.
S=/data/tsw/tmp/h357.yZYnu0; cd $S
PAY=/data/tsw/checkout/packages/host-linux-x64-gnu
for r in a b c; do rig/host.sh $r stop > /dev/null 2>&1; done
rm -rf $S/a $S/b $S/home/.local/share $S/cfg-a $S/cfg-b $S/cfg-c $S/p/plain-2
mkdir -m 700 $S/a $S/b; mkdir -p $S/cfg-a $S/cfg-b $S/cfg-c
digest=$(head -c -1 $PAY/payload-manifest.json | sha256sum | cut -d ' ' -f 1)
for r in a b; do rig/host.sh $r start --payload-dir $PAY --payload-manifest-digest $digest < /dev/null | cut -c1-80; done
rig/seed.sh a alpha - 5 Aalpha | tail -1; rig/seed.sh a beta - 4 Abeta > /dev/null; rig/seed.sh a alpha-2 - 3 Aalpha2 > /dev/null; rig/seed.sh a Alpha - 2 AAlpha > /dev/null
rig/seed.sh a alpha $S/p/alpha 6 APalpha > /dev/null; rig/seed.sh a beta $S/p/beta 7 APbeta > /dev/null; rig/seed.sh a plain $S/p/plain 8 APplain > /dev/null
rig/seed.sh b alpha - 9 Balpha > /dev/null; rig/seed.sh b alpha $S/p/alpha 10 BPalpha > /dev/null
export LOG=$S/out/slips-2.log; : > $LOG
t() { rig/t.sh "$@" > /dev/null; }
t 00-right-show a "the count of the workspace alpha (control, typed right)" 'host workspace show --workspace alpha'
t 01-right-archive a "archive the workspace alpha (control, typed right)" 'host workspace archive --workspace alpha --operator op-1'
t 02-right-show-archived a "read it back (control)" 'host workspace show --workspace alpha'
t 03-right-restore a "restore the workspace alpha (control, typed right)" 'host workspace restore --workspace alpha --operator op-1'
t 04-right-archive-project a 'archive the project at $P/alpha (control, typed right)' 'host workspace archive --workspace alpha --directory $P/alpha --operator op-1'
t 05-right-restore-project a 'restore the project at $P/alpha (control, typed right)' 'host workspace restore --workspace alpha --directory $P/alpha --operator op-1'
t 06-right-delete a "delete the memory of the workspace alpha (control, typed right)" 'host workspace delete-memory --workspace alpha --operator op-1'
t 07-right-delete-again a "the same line again, as the README says for pending" 'host workspace delete-memory --workspace alpha --operator op-1'
rig/reset.sh > /dev/null
for n in 1 2 3; do rig/battery$n.sh > /dev/null 2>&1; done
mkdir -p $S/home/.local; mkdir -m 700 $S/home/.local/share
rig/host.sh c start --payload-dir $PAY --payload-manifest-digest $digest < /dev/null | cut -c1-80
rig/seed.sh c alpha - 11 Calpha > /dev/null; rig/seed.sh c alpha $S/p/alpha 12 CPalpha > /dev/null
key() { rig/seed.sh "$1" "$2" "$3" 1 "$4" | sed 's/.*"object_id":"\([^"]*\)".*/\1/'; }
read oka oka2 okb okp okp2 <<< "$(sed 's/[a-z0-9]*=//g' out/keys.txt)"
ka=$(key a alpha - Ke1); ka2=$(key a alpha - Ke2); kb=$(key a beta - Ke3); kp=$(key a alpha $S/p/alpha Ke4); kp2=$(key a alpha $S/p/alpha Ke5)
echo "ka=$ka ka2=$ka2 kb=$kb kp=$kp kp2=$kp2" > out/keys-2.txt
sed "s/$oka/$ka/g; s/$oka2/$ka2/g; s/$okb/$kb/g; s/$okp2/$kp2/g; s/$okp/$kp/g; s/${oka2%?}0/${ka2%?}0/g" rig/battery4.sh > rig/battery4-second.sh; chmod +x rig/battery4-second.sh
rig/battery4-second.sh > /dev/null 2>&1
rig/battery5.sh > /dev/null 2>&1
rig/battery6.sh > /dev/null 2>&1
grep -c '^## ' $LOG
rig/census.sh
