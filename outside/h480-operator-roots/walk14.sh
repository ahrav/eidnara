#!/bin/bash
# walk14.sh: provider keys and the slip. A restart under the slip from a terminal that carries two made-up keys was
# refused (walk13). Here the same terminal stops and starts in two commands, and the second organization then asks
# for a restart of its own daemon from its own terminal, which carries no key. Every value is made up for this run.
. ~/research/outside/h480/rig.sh
keyed() { env -i PATH="$BASEPATH" HOME="$S/acme" XDG_DATA_HOME="$S/globex/data" ANTHROPIC_API_KEY=made-up-anthropic-of-zorvexa OPENAI_API_KEY=made-up-openai-of-zorvexa "$@" < /dev/null; }
short() { grep -v -E '^Check |^Versions|^Readiness|^Capture'; }
who() { for pid in $(ps -u "$(id -un)" -o pid,args | grep -E 'eidnara-host serve' | grep -v grep | awk '{print $1}'); do echo "pid $pid serves $(readlink /proc/$pid/fd/1 | sed "s|$S/||; s|/.eidnara-coordination/eidnara.log||") with $(tr '\0' '\n' < /proc/$pid/environ | grep -E '^HOME=' | sed "s|$S/||")"; done | grep globex; }
echo "### [globex] eidnara daemon restart (its own terminal, no key)"; as globex eidnara daemon restart 2>&1 | short; echo "--- exit ${PIPESTATUS[0]}"; who
echo "### [acme-as-globex + two made-up keys] eidnara daemon restart"; keyed eidnara daemon restart 2>&1 | short; echo "--- exit ${PIPESTATUS[0]}"; who
echo "### [acme-as-globex + two made-up keys] eidnara daemon stop"; keyed eidnara daemon stop 2>&1 | short; echo "--- exit ${PIPESTATUS[0]}"
echo "### [acme-as-globex + two made-up keys] eidnara daemon start"; keyed eidnara daemon start 2>&1 | short; echo "--- exit ${PIPESTATUS[0]}"; who
echo "### [globex] eidnara daemon status (its own terminal, no key)"; as globex eidnara daemon status 2>&1 | short; echo "--- exit ${PIPESTATUS[0]}"
echo "### [globex] eidnara daemon restart (its own terminal, no key)"; as globex eidnara daemon restart 2>&1 | short; echo "--- exit ${PIPESTATUS[0]}"; who
echo "### [globex] eidnara daemon stop, then start (its own terminal, no key)"; as globex eidnara daemon stop 2>&1 | short; as globex eidnara daemon start 2>&1 | short; who
echo "### [globex] eidnara daemon restart (its own terminal, no key)"; as globex eidnara daemon restart 2>&1 | short; echo "--- exit ${PIPESTATUS[0]}"; who
