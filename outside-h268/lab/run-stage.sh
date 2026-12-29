#!/bin/bash
# run-stage.sh NAME [MUT]: the product's own daemon on an equal copy of state0 (as run-real.sh), for the launcher's
# own derived things under eidnara/lifecycle: started (timed), stopped, the mutation muts/MUT.sh applied where the
# root lies (none: the control), started again (timed), `status` and `search status` 20 s later, stopped.
S=/data/tsw/tmp/h268.CwYOBU
name=$1; mut=$2
P=/data/tsw/checkout/packages/host-linux-x64-gnu
H=$P/payload/bin/eidnara-host
DIGEST=d783e2c977f33c214bbc35d515a85daa61c16bdafa357f6b87bfc443af8d2589
out=$S/stage-$name.txt
mkdir -p $S/$name/d $S/$name/config/eidnara $S/$name/home $S/$name/tmp
chmod 700 $S/$name/d
rsync -a $S/state0/d/ $S/$name/d/
cp $S/state0/d/fixture-config/eidnara/eidnara.jsonc $S/$name/config/eidnara/eidnara.jsonc
run() { echo "\$ eidnara-host $*" >> $out; t0=$(date +%s.%N); env -i PATH=/usr/bin:/bin HOME=$S/$name/home XDG_DATA_HOME=$S/$name/d XDG_CONFIG_HOME=$S/$name/config TMPDIR=$S/$name/tmp $H "$@" >> $out 2>&1; rc=$?; echo "exit=$rc after $(echo "$(date +%s.%N) - $t0" | bc | cut -c1-6) s" >> $out; }
: > $out
echo "# $(date -u +%T) first start of the copy" >> $out
run start --payload-dir $P --payload-manifest-digest $DIGEST
sleep 12
run stop
sleep 1
( cd $S/$name/d/eidnara/lifecycle && find . -type f -printf '%s %p\n' | sort -k2 ) > $S/stage-$name.before.txt
if [ -n "$mut" ]; then echo "# $(date -u +%T) mutation $mut" >> $out; bash /home/tsw/research/outside/h268/lab/muts/$mut.sh $S/$name >> $out 2>&1; else echo "# no mutation (the control)" >> $out; fi
echo "# $(date -u +%T) second start, where the root lies" >> $out
run start --payload-dir $P --payload-manifest-digest $DIGEST
sleep 20
echo "# $(date -u +%T) 20 s behind the second start" >> $out
run status
run search status
run stop
( cd $S/$name/d/eidnara/lifecycle && find . -type f -printf '%s %p\n' | sort -k2 ) > $S/stage-$name.after.txt
echo "# the daemon's log, second start on" >> $out
awk -v t="$(grep 'second start' $out | cut -c3-10)" '$0 >= "2026-12-29T" t' $S/$name/d/.eidnara-coordination/eidnara.log 2>/dev/null | cut -c1-400 | tail -25 >> $out
echo "RUN-STAGE-DONE $name $(date -u +%T)" >> $out
