#!/bin/bash
# walk7.sh: eidnara-host stop and start by hand, as the organization itself and under the slip.
. ~/research/outside/h480/rig.sh
run acme "$HOSTBIN" stop
run acme "$HOSTBIN" start
run acme-as-globex "$HOSTBIN" stop
run acme-as-globex "$HOSTBIN" start
echo "@@ behind them: acme $(as acme eidnara daemon status | head -1); globex $(as globex eidnara daemon status | head -1)"
for pid in $(ps -u "$(id -un)" -o pid,args | grep -E 'eidnara-host serve' | grep -v grep | awk '{print $1}'); do echo "pid $pid serves $(readlink /proc/$pid/fd/1 | sed "s|$S/||; s|/.eidnara-coordination/eidnara.log||") with $(tr '\0' '\n' < /proc/$pid/environ | grep -E '^HOME=' | sed "s|$S/||")"; done
echo "@@ the second organization takes its daemon back"
run globex eidnara daemon restart
