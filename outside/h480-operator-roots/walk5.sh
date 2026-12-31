#!/bin/bash
# walk5.sh: what is left of the operator's surfaces: eidnara doctor, search disable, the process list, the daemon's log.
. ~/research/outside/h480/rig.sh
for who in acme acme-as-globex acme-noxdg; do
  run "$who" eidnara doctor
  run "$who" eidnara review list --project "$S/proj/harbor"
done
echo "@@ the process list as the README has the operator read it (ps -u \$(id -un) -o pid,stat,args), the lines of eidnara-host"
ps -u "$(id -un)" -o pid,stat,args | grep -E 'eidnara-host( |$)' | grep -v grep
echo "@@ whose daemon each is, by /proc/<pid>/fd/1 as the README says"
for pid in $(ps -u "$(id -un)" -o pid,args | grep -E 'eidnara-host serve' | grep -v grep | awk '{print $1}'); do echo "$pid -> $(readlink /proc/$pid/fd/1)"; done
echo "@@ the first lines of each daemon's log"
for root in "$S/acme/data" "$S/globex/data"; do echo "## ${root#$S/}/.eidnara-coordination/eidnara.log ($(wc -l < "$root/.eidnara-coordination/eidnara.log") lines)"; head -5 "$root/.eidnara-coordination/eidnara.log" | cut -c1-400; echo "lines that name the root's path: $(grep -c -F "$root" "$root/.eidnara-coordination/eidnara.log")"; done
echo "@@ search disable with the variable left out (the login's root)"
run login "$HOSTBIN" search disable
run login "$HOSTBIN" search status
