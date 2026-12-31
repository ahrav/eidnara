#!/bin/bash
# walk13.sh: what the daemon of the second organization's root holds behind a restart under the slip, where the first
# organization's terminal carries two made-up provider keys: the names in the daemon's environment, and whether the
# made-up values stand there. Every value here is made up for this run; the launch has no other variable (env -i).
. ~/research/outside/h480/rig.sh
names() { for pid in $(ps -u "$(id -un)" -o pid,args | grep -E 'eidnara-host serve' | grep -v grep | awk '{print $1}'); do
  root=$(readlink /proc/$pid/fd/1 | sed "s|$S/||; s|/.eidnara-coordination/eidnara.log||")
  echo "pid $pid serves $root: variables $(tr '\0' '\n' < /proc/$pid/environ | cut -d= -f1 | sort | tr '\n' ' '); made-up values of zorvexa in it: $(tr '\0' '\n' < /proc/$pid/environ | grep -c 'made-up-.*-of-zorvexa')"; done; }
run globex eidnara daemon restart
names
echo "@@ the first organization's terminal, with its two made-up keys, restarts with the second one's root in the variable"
echo "### [acme-as-globex + keys] eidnara daemon restart"
env -i PATH="$BASEPATH" HOME="$S/acme" XDG_DATA_HOME="$S/globex/data" ANTHROPIC_API_KEY=made-up-anthropic-of-zorvexa OPENAI_API_KEY=made-up-openai-of-zorvexa eidnara daemon restart < /dev/null 2>&1 | grep -v -E '^Check |^Versions'
names
echo "@@ the second organization takes its daemon back"
run globex eidnara daemon restart
names
