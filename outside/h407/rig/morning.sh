#!/bin/bash
# morning.sh: the second operator's lines, the next morning: a new shell, the daemon started again, the README and
# docs/portable-contract.md in hand, and of yesterday only the ids that a colleague remembers (seat h407).
S=/data/tsw/tmp/h407.idhBxC
O=${OUT:-$S/out}; export LOG=$O/morning.log
T=$S/rig/t.sh; W="host workspace"
$T M00 second "host start < /dev/null"
sleep 3
# Q1: which workspaces does this data root hold?
$T M01 second "$W"
$T M02 second "$W list"
$T M03 second "$W show"
$T M04 second "$W show --all"
$T M05 second "host --help 2>&1 | grep -c -i -E 'list|workspaces'; host --help 2>&1 | wc -l"
$T M06 second "host status"
$T M07 second "ls \$D \$D/eidnara \$D/eidnara/context \$D/eidnara/context/kernel | tr '\n' ' '"
$T M08 second "grep -r -l -a -e w-stand -e w-back -e w-out -e w-erase -e w-gone -e w-again -e w-near -e w-stnad \$D --exclude-dir=lifecycle | wc -l"
# Q2: what state is each in?  Q3-Q5: what was done to it, under which --operator, when?
for ws in w-stand w-back w-out w-erase w-gone w-again w-near w-nobody; do $T M1-$ws second "$W show --workspace $ws"; done
$T M1-proj second "$W show --workspace any --directory \$P/proj"
$T M1-pnear second "$W show --workspace any --directory \$P/pnear"
$T M20 second "wc -lc < \$D/.eidnara-coordination/eidnara.log; grep -c -i -E 'archiv|restor|eras|delet|export|opr-|workspace' \$D/.eidnara-coordination/eidnara.log"
$T M21 second "cat \$D/.eidnara-coordination/eidnara.log"
$T M22 second "host search status"
$T M23 second "$W show --workspace w-back --history 2>&1 | head -3; $W show --workspace w-back --history 2>&1 | wc -l"
$T M24 second "$W show --workspace w-back --operator opr-zed 2>&1 | head -3"
# Q7: which workspace does the file that an export left belong to?
$T M30 second "ls -l \$X | sed 's/ [a-z]* [a-z]* / /'"
$T M31 second "head -c 300 \$X/w-out.mem | tr -c '[:print:]\n' '.'; echo; grep -a -c -e w-out -e opr-eve -e 2026-12 -e 05:04 \$X/w-out.mem; stat -c '%s bytes, mode %a' \$X/w-out.mem"
