#!/bin/bash
# replay.sh <giving> <receiving, clean> <receiving, whose own alpha holds the names m05 and m08> <tag>
# The findings' lines of the seat h482 a second time, on three data roots that no line was typed under before.
S=/data/tsw/tmp/h482.IDlIqV
J=$1; K=$2; K2=$3; TAG=$4
export LOG=$S/out/replay-$TAG.log; export LOOKS=$S/out/looks-replay-$TAG.log
T=$S/rig/t.sh; C=$S/carry-$TAG; mkdir -p $C/$J $C/$K $C/$K2
look() { A=$J B=$K NB=alpha-2 $S/rig/look.sh $TAG "$1" > /dev/null; }
for r in $J $K $K2; do mkdir -m 700 $S/$r; $S/rig/cli.sh $r daemon start < /dev/null > /dev/null 2>&1; done
RECV_NAMES="5 8" $S/rig/world.sh $J $K2 $TAG > /dev/null
$S/rig/recv2.sh $K $TAG > /dev/null 2>&1
sleep 10; look "P00 before anything"; sleep 5; look "P00b control, no line typed"
# --- the section's lines on the giving root
NOTE="show" $T $J workspace show --workspace alpha > /dev/null
NOTE="archive" $T $J workspace archive --workspace alpha --operator op-h482 > /dev/null 2>&1
NOTE="export" $T $J workspace export --workspace alpha --operator op-h482 --to $C/$J/alpha.mem > /dev/null 2>&1
cp $C/$J/alpha.mem $C/$K/; cp $C/$J/alpha.mem $C/$K2/
look "P01 behind archive and export on the giving root"
# --- F2: the section's line as given, then the people
NOTE="F2: the section's import line as given (no --principal)" $T $K workspace import --workspace alpha --operator op-h482 --from $C/$K/alpha.mem > /dev/null 2>&1
NOTE="F2: the import again with both people named" $T $K workspace import --workspace alpha --operator op-h482 --from $C/$K/alpha.mem --principal ana=anna --principal ben=benny > /dev/null 2>&1
NOTE="show" $T $K workspace show --workspace alpha > /dev/null
NOTE="F2: archive the received workspace to read it back" $T $K workspace archive --workspace alpha --operator op-h482 > /dev/null 2>&1
NOTE="F2: export of the received workspace" $T $K workspace export --workspace alpha --operator op-h482 --to $C/$K/alpha-back.mem > /dev/null 2>&1
NOTE="restore" $T $K workspace restore --workspace alpha --operator op-h482 > /dev/null 2>&1
printf 'lines with an author that is no own record: in the giving root%ss file %s, in the file that the receiving root wrote %s\n' "'" "$(grep '"author"' $C/$J/alpha.mem | grep -vc '"own"')" "$(grep '"author"' $C/$K/alpha-back.mem | grep -vc '"own"')" >> $LOG
look "P02 behind the imports on the clean receiving root"
# --- the way back while the giving root has not ended, and a hand-over inside one data root
cp $C/$K/alpha-back.mem $C/$J/
NOTE="way back, giving root still archived" $T $J workspace import --workspace alpha --operator op-h482 --from $C/$J/alpha-back.mem --principal anna=ana --principal benny=ben > /dev/null 2>&1
NOTE="inside one data root: the giving root's own file under a new id" $T $J workspace import --workspace alpha-renamed --operator op-h482 --from $C/$J/alpha.mem --principal ana=ana --principal ben=ben > /dev/null 2>&1
# --- the giving root's end, as the section's last sentence gives it
NOTE="end: delete-memory" $T $J workspace delete-memory --workspace alpha --operator op-h482 > /dev/null 2>&1
NOTE="end: delete-memory again" $T $J workspace delete-memory --workspace alpha --operator op-h482 > /dev/null 2>&1
NOTE="end: restore" $T $J workspace restore --workspace alpha --operator op-h482 > /dev/null 2>&1
NOTE="F4: the way back behind the end, same id" $T $J workspace import --workspace alpha --operator op-h482 --from $C/$J/alpha-back.mem --principal anna=ana --principal benny=ben > /dev/null 2>&1
NOTE="F4: the way back behind the end, a free id" $T $J workspace import --workspace alpha-home --operator op-h482 --from $C/$J/alpha-back.mem --principal anna=ana --principal benny=ben > /dev/null 2>&1
look "P03 behind the way back and the giving root's end"
# --- F1: to do the import over on the receiving root
NOTE="F1: take the received memory away to do the import over" $T $K workspace delete-memory --workspace alpha --operator op-h482 > /dev/null 2>&1
NOTE="F1: delete-memory again" $T $K workspace delete-memory --workspace alpha --operator op-h482 > /dev/null 2>&1
NOTE="F1: the import again, same id" $T $K workspace import --workspace alpha --operator op-h482 --from $C/$K/alpha.mem --principal ana=anna --principal ben=benny > /dev/null 2>&1
NOTE="F1: the import again, a free id" $T $K workspace import --workspace alpha-2nd --operator op-h482 --from $C/$K/alpha.mem --principal ana=anna --principal ben=benny > /dev/null 2>&1
NOTE="show alpha" $T $K workspace show --workspace alpha > /dev/null
NOTE="show alpha-2nd" $T $K workspace show --workspace alpha-2nd > /dev/null
# --- the slip of the id: another workspace of the giving root, read in under the neighbour gamma
NOTE="slip: archive Alpha" $T $J workspace archive --workspace Alpha --operator op-h482 > /dev/null 2>&1
NOTE="slip: export Alpha" $T $J workspace export --workspace Alpha --operator op-h482 --to $C/$J/Alpha.mem > /dev/null 2>&1
cp $C/$J/Alpha.mem $C/$K/
NOTE="slip: the import under the neighbour's id gamma" $T $K workspace import --workspace gamma --operator op-h482 --from $C/$K/Alpha.mem > /dev/null 2>&1
NOTE="show gamma" $T $K workspace show --workspace gamma > /dev/null
for k in $(grep -o '"object_id":"mem_[0-9a-f]*"' $C/$K/Alpha.mem | cut -d'"' -f4); do NOTE="slip: the way apart, one erase a record" $T $K workspace erase-record --workspace gamma --key $k --operator op-h482 > /dev/null 2>&1; done
NOTE="show gamma" $T $K workspace show --workspace gamma > /dev/null
NOTE="slip: the file under the id that was meant" $T $K workspace import --workspace Alpha --operator op-h482 --from $C/$K/Alpha.mem > /dev/null 2>&1
look "P04 behind the delete, the stopped imports, the slip and its erases on the receiving root (gamma is the slip's own target)"
# --- F3: a receiving root whose own alpha holds two of the file's ids
NOTE="F3: import under a free id on a root whose own alpha wrote under the names m05 and m08" $T $K2 workspace import --workspace alpha-from-a --operator op-h482 --from $C/$K2/alpha.mem --principal ana=anna --principal ben=benny > /dev/null 2>&1
NOTE="show the half" $T $K2 workspace show --workspace alpha-from-a > /dev/null
NOTE="F3: the same command again" $T $K2 workspace import --workspace alpha-from-a --operator op-h482 --from $C/$K2/alpha.mem --principal ana=anna --principal ben=benny > /dev/null 2>&1
NOTE="F3: under the id that the root's own alpha has" $T $K2 workspace import --workspace alpha --operator op-h482 --from $C/$K2/alpha.mem --principal ana=anna --principal ben=benny > /dev/null 2>&1
NOTE="show the root's own alpha" $T $K2 workspace show --workspace alpha > /dev/null
echo "replay $TAG: $(grep -c '^### R' $LOG) records"
