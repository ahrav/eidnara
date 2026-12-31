#!/bin/bash
# window.sh <label> <seconds> <args of eidnara-host...>: the line typed again and again for <seconds>, while something
# else goes on; every distinct pair of standard output and standard error with its count and its exit status.
S=/data/tsw/tmp/h389.lhcnPC; label=$1; secs=$2; shift 2
end=$(( $(date +%s) + secs )); : > $S/t/w.all
while [ $(date +%s) -lt $end ]; do
  out=$($S/rig/host.sh a "$@" 2>$S/t/w.err); rc=$?
  echo "exit $rc | stdout: $(echo "$out" | sed 's/"at":"[^"]*"/"at":"..."/') | stderr: $(cut -c1-150 $S/t/w.err | tr '\n' ' ')" >> $S/t/w.all
done
{ echo "## $label: $(wc -l < $S/t/w.all) lines typed in $secs s: host $*"; sort $S/t/w.all | uniq -c | sort -rn; echo; } | sed "s|$S|\$S|g" | tee -a $S/out/windows.log
