#!/bin/bash
# h348 rig: one way, one harness: break the file, start the harness and probe, ask the doctor, repair by the
# notice's words (a whole file with the list ["bash"], the harness started again), probe again.
# usage: walk.sh p|o WAY [cold]     cold: the daemon is stopped ahead of the broken start
S=/data/tsw/tmp/h348.aQ8yDF
export PATH=/opt/node/line-24/bin:$PATH
U=$1; W=$2; MODE=${3:-warm}
E=$S/${U}env.sh
[ "$U" = p ] && H=pi || H=opencode
P=""; [ "$MODE" = cold ] && P=c; [ "$MODE" = proto ] && P=x
LOG=$S/$U/d/.eidnara-coordination/eidnara.log
ROW=$S/run/$U-$P$W.row
stands() { # the count of files under the data root that hold the marker of probe $1, kind $2
  grep -rlaF -- "zq${U}$1$2" $S/$U/d/eidnara $S/$U/d/.eidnara-coordination 2>/dev/null | wc -l
}
said() { # lines of the session of probe $1 that name the list
  grep -a -i "transient" $S/run/$U$1.out | grep -a -v "YOU:\|SHELL:\|Eidnara Status"
}
if [ "$MODE" = cold ]; then (cd $S/$U/w && $E eidnara daemon stop > $S/run/$U-$P$W.stop 2>&1); fi
L0=$(wc -l < $LOG 2>/dev/null || echo 0)
$S/rig/ways.sh break $U $W
$S/rig/probe.sh $U $P${W}x > /dev/null 2>&1
(cd $S/$U/w && $E eidnara doctor --harness $H > $S/run/$U-$P$W.doctor 2>&1)
bx=$(stands $P${W}x b); rx=$(stands $P${W}x r)
nx=$(said $P${W}x | wc -l)
$S/rig/ways.sh repair $U
$S/rig/probe.sh $U $P${W}y > /dev/null 2>&1
by=$(stands $P${W}y b); ry=$(stands $P${W}y r); ny=$(said $P${W}y | wc -l); starts=1
if [ "$ry" = 0 ]; then
  $S/rig/probe.sh $U $P${W}z > /dev/null 2>&1
  by=$(stands $P${W}z b); ry=$(stands $P${W}z r); starts=2
  if [ "$ry" = 0 ]; then
    (cd $S/$U/w && $E eidnara daemon stop >> $S/run/$U-$P$W.stop 2>&1)
    $S/rig/probe.sh $U $P${W}zz > /dev/null 2>&1
    by=$(stands $P${W}zz b); ry=$(stands $P${W}zz r); starts="2 and a daemon stop"
  fi
fi
tail -n +$((L0 + 1)) $LOG > $S/run/$U-$P$W.dlog 2>/dev/null
{
echo "ROW $U $W $MODE"
echo "  broken start : shell word in $bx files, read word in $rx files; tool calls run: $(grep -a -c 'PI-TOOL\|OC-TOOL' $S/run/$U$P${W}x.out)"
echo "  session lines that name the list: $nx"
said $P${W}x | cut -c1-900 | sed 's/^/    | /'
echo "  other notices of the broken start:"
grep -a "notify\|TOAST" $S/run/$U$P${W}x.out | grep -a -v -i "transient\|Eidnara Status" | cut -c1-700 | sed 's/^/    | /'
echo "  status of the broken start, lines with config or warning:"
grep -a -i "transient\|config\|warning\|memory:" $S/run/$U$P${W}x.status | cut -c1-500 | sed 's/^/    | /'
echo "  doctor: $(grep -a 'Summary:' $S/run/$U-$P$W.doctor | sed 's/^[^S]*//')"
sed 's/\x1b\[[0-9;?]*[a-zA-Z]//g' $S/run/$U-$P$W.doctor | grep -a "WARN\|FAIL" | grep -a -v "Summary\|Look for" | cut -c1-700 | sed 's/^/    | /'
echo "  daemon log, lines of this way that name the list or the file: $(grep -a -c 'transient\|configuration file\|config warning' $S/run/$U-$P$W.dlog)"
grep -a 'transient\|configuration file\|config warning' $S/run/$U-$P$W.dlog | cut -c1-600 | sort | uniq -c | sed 's/^/    | /' | head -6
echo "  repaired     : shell word in $by files, read word in $ry files, after $starts start(s); session lines that name the list at the first start behind the repair: $ny"
} > $ROW 2>&1
cat $ROW
