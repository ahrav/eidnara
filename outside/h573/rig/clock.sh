#!/bin/bash
# clock.sh <person> <days> <wait seconds>: the person's daemon stopped on the host's clock and started again by `eidnara daemon start` under a
# clock moved by <days> for its own processes alone (rig/clockshim.c by LD_PRELOAD, which puts itself back into the cleaned environment
# that the launcher gives the daemon; the host's clock stays), then a wait for the daemon's maintenance passes, and a stop.
S=/data/tsw/tmp/h573.Gg9KuU
p=$1; days=$2; wait=$3
source $S/rig/env.sh "$p" || exit 9
cd $HOME/work/shop 2>/dev/null || cd $HOME
echo "[$(date -u +%T) host clock] eidnara daemon stop: $(eidnara daemon stop 2>&1 | head -1)"
echo "[$(date -u +%T) host clock] eidnara daemon status: $(eidnara daemon status 2>&1 | head -1)"
(
export LD_PRELOAD=$S/rig/clockshim.so H573_CLOCK_OFFSET_SECONDS=${OFFSET_S:-$((days*86400))}
echo "the daemon's clock, ${OFFSET_S:-$((days*86400))} s on: $(date -u '+%Y-%m-%d %T')"
echo "eidnara daemon start: $(eidnara daemon start 2>&1 | head -1)"
)
pid=$(ps -u $(id -u) -o pid=,args= | grep 'eidnara-host serve' | grep -v grep | while read q rest; do tr '\0' '\n' < /proc/$q/environ 2>/dev/null | grep -q "^HOME=$HOME$" && echo $q; done | head -1)
echo "the daemon: pid $pid; shim mapped: $(grep -c clockshim /proc/$pid/maps 2>/dev/null); $(tr '\0' '\n' < /proc/$pid/environ | grep '^H573_CLOCK')"
sleep "$wait"
echo "[$(date -u +%T) host clock] waited $wait s; last log lines:"; tail -2 $HOME/.local/share/.eidnara-coordination/eidnara.log | cut -c1-160
[ -n "$KEEP" ] || echo "[$(date -u +%T) host clock] eidnara daemon stop: $(eidnara daemon stop 2>&1 | head -1)"
