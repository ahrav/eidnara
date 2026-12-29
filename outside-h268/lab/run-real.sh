#!/bin/bash
# run-real.sh NAME [MUT]: the product's own daemon (`eidnara-host start` of the payload that `bun run payload:release`
# built from the tip) on an equal copy of state0 under <S>/NAME/d, with a configuration directory and a HOME of its
# own: started (the copy's own rebuild), asked, stopped; the mutation muts/MUT.sh applied where the root lies (none:
# the control); started again, asked at 15 s and 75 s, the operator's `search rebuild` tried, asked again, stopped.
# No session and no model: the search lifecycle alone. Every command and its output goes to <S>/real-NAME.txt.
S=/data/tsw/tmp/h268.CwYOBU
name=$1; mut=$2
P=/data/tsw/checkout/packages/host-linux-x64-gnu
H=$P/payload/bin/eidnara-host
DIGEST=d783e2c977f33c214bbc35d515a85daa61c16bdafa357f6b87bfc443af8d2589
out=$S/real-$name.txt
mkdir -p $S/$name/d $S/$name/config/eidnara $S/$name/home $S/$name/tmp
chmod 700 $S/$name/d
rsync -a $S/${H268_FROM:-state0}/d/ $S/$name/d/
cp $S/${H268_FROM:-state0}/d/fixture-config/eidnara/eidnara.jsonc $S/$name/config/eidnara/eidnara.jsonc
run() { echo "\$ eidnara-host $*" >> $out; env -i PATH=/usr/bin:/bin HOME=$S/$name/home XDG_DATA_HOME=$S/$name/d XDG_CONFIG_HOME=$S/$name/config TMPDIR=$S/$name/tmp $H "$@" >> $out 2>&1; echo "exit=$?" >> $out; }
: > $out
echo "# $(date -u +%T) first start of the copy" >> $out
run start --payload-dir $P --payload-manifest-digest $DIGEST
sleep 14
run search status
run stop
sleep 2
if [ -n "$mut" ]; then echo "# $(date -u +%T) mutation $mut" >> $out; bash /home/tsw/research/outside/h268/lab/muts/$mut.sh $S/$name >> $out 2>&1; else echo "# no mutation (the control)" >> $out; fi
echo "# $(date -u +%T) second start, where the root lies" >> $out
run start --payload-dir $P --payload-manifest-digest $DIGEST
sleep 15
echo "# $(date -u +%T) 15 s behind the second start" >> $out
run search status
sleep 60
echo "# $(date -u +%T) 75 s behind the second start" >> $out
run search status
run status
run search rebuild
sleep 10
echo "# $(date -u +%T) 10 s behind the operator's rebuild" >> $out
run search status
run stop
echo "# the daemon's log lines on the search lifecycle" >> $out
grep -h -i 'search lifecycle' $S/$name/d/.eidnara-coordination/eidnara.log* 2>/dev/null | tail -20 >> $out
echo "RUN-REAL-DONE $name $(date -u +%T)" >> $out
