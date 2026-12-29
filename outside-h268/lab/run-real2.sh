#!/bin/bash
# run-real2.sh NAME [MUT]: the product's own daemon on an equal copy of state0 with the mutation muts/MUT.sh applied
# before its first start (none: the control): started, `status` 12 s later, three Finds with their Reads through
# `eidnara-host gateway` under version 2, `search status`, stopped; then the daemon's whole log.
S=/data/tsw/tmp/h268.CwYOBU
name=$1; mut=$2
P=/data/tsw/checkout/packages/host-linux-x64-gnu
H=$P/payload/bin/eidnara-host
DIGEST=d783e2c977f33c214bbc35d515a85daa61c16bdafa357f6b87bfc443af8d2589
out=$S/real2-$name.txt
mkdir -p $S/$name/d $S/$name/config/eidnara $S/$name/home $S/$name/tmp
chmod 700 $S/$name/d
rsync -a $S/${H268_FROM:-state0}/d/ $S/$name/d/
cp $S/${H268_FROM:-state0}/d/fixture-config/eidnara/eidnara.jsonc $S/$name/config/eidnara/eidnara.jsonc
run() { echo "\$ eidnara-host $*" >> $out; t0=$(date +%s.%N); env -i PATH=/usr/bin:/bin HOME=$S/$name/home XDG_DATA_HOME=$S/$name/d XDG_CONFIG_HOME=$S/$name/config TMPDIR=$S/$name/tmp $H "$@" >> $out 2>&1; rc=$?; echo "exit=$rc after $(echo "$(date +%s.%N) - $t0" | bc | cut -c1-6) s" >> $out; }
: > $out
if [ -n "$mut" ]; then echo "# mutation $mut" >> $out; bash /home/tsw/research/outside/h268/lab/muts/$mut.sh $S/$name >> $out 2>&1; else echo "# no mutation (the control)" >> $out; fi
echo "# $(date -u +%T) start" >> $out
run start --payload-dir $P --payload-manifest-digest $DIGEST
sleep 12
run status
echo "\$ bun tools/gateway.ts <root> <project A> 2 irrowane dunmarrow dravenquil" >> $out
( cd /data/tsw/checkout/packages/e2e-tests && env -i PATH=/opt/node/line-24/bin:/usr/bin:/bin HOME=$S/$name/home H268_HOME=$S/$name/home /usr/bin/bun /home/tsw/research/outside/h268/tools/gateway.ts $S/$name/d $S/proj 2 irrowane dunmarrow dravenquil ) 2>&1 | cut -c1-700 >> $out
run search status
run stop
echo "# the daemon's log" >> $out
cut -c1-420 $S/$name/d/.eidnara-coordination/eidnara.log 2>/dev/null | tail -30 >> $out
echo "RUN-REAL2-DONE $name $(date -u +%T)" >> $out
