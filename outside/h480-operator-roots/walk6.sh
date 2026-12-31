#!/bin/bash
# walk6.sh: a restart under the slip leaves the second organization's root served under the first one's HOME.
. ~/research/outside/h480/rig.sh
stmt() { printf '{"workspace":"ws-1","existing_project":false,"write":{"put":{"name":"%s","memory":{"category":"FACT","summary":"%s","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}}}}' "$1" "$2"; }
envof() { for pid in $(ps -u "$(id -un)" -o pid,args | grep -E 'eidnara-host serve' | grep -v grep | awk '{print $1}'); do echo "pid $pid serves $(readlink /proc/$pid/fd/1 | sed "s|$S/||; s|/.eidnara-coordination/eidnara.log||") with $(tr '\0' '\n' < /proc/$pid/environ | grep -E '^HOME=' | sed "s|$S/||")"; done; }
echo "@@ step 0: the second organization's own daemon, started by itself, and a memory of its own"
run globex eidnara daemon restart
run globex "$HOSTBIN" gateway --seed "$(stmt third 'the ferry of quimbly leaves at noon')"
echo "### [globex] tool-mode Find of 'quimbly'"; ~/research/outside/h480/find.sh globex quimbly
envof
echo "@@ step 1: the first organization turns its own memory off, as the README's Configuration gives it"
mkdir -p "$S/acme/.config/eidnara"
printf '{ "memory": { "enabled": false } }\n' > "$S/acme/.config/eidnara/eidnara.jsonc"
echo "wrote $S/acme/.config/eidnara/eidnara.jsonc: $(cat "$S/acme/.config/eidnara/eidnara.jsonc")"
echo "@@ step 2: its operator restarts the daemon, with the second organization's root in the variable"
run acme-as-globex eidnara daemon restart
envof
echo "@@ step 3: the second organization, by its own launch (its HOME, its root), asks for its own memory"
echo "### [globex] tool-mode Find of 'quimbly'"; ~/research/outside/h480/find.sh globex quimbly
run globex eidnara daemon status
run globex "$HOSTBIN" workspace show --workspace ws-1
echo "@@ the second organization's own configuration file: $(ls "$S/globex/.config/eidnara/" 2>&1)"
echo "@@ the last lines of the log under the second organization's root"
tail -4 "$S/globex/data/.eidnara-coordination/eidnara.log" | cut -c1-300
echo "@@ step 4: the second organization restarts its own daemon, and asks again"
run globex eidnara daemon restart
envof
echo "### [globex] tool-mode Find of 'quimbly'"; ~/research/outside/h480/find.sh globex quimbly
rm -f "$S/acme/.config/eidnara/eidnara.jsonc"
run acme eidnara daemon restart
