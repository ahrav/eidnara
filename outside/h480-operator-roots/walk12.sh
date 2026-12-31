#!/bin/bash
# walk12.sh: two more forms of the slip: the variable set to nothing (an unset shell variable behind it) and set to a
# relative path, under the first organization's HOME, on the prototype build.
. ~/research/outside/h480/rig.sh
BIND='{"request_id":"launch","versions":[1],"workspace":"ws-1","principal":"me","host_session":"tools-1","sources":["memory"],"operations":["find","read"]}'
for value in "" "acme/data"; do
  echo "@@ XDG_DATA_HOME='$value' with HOME=$S/acme"
  e() { env -i PATH="$BASEPATH" HOME="$S/acme" XDG_DATA_HOME="$value" "$@" </dev/null; echo "--- exit $?"; }
  for cmd in "status" "probe" "stop" "search status" "workspace show --workspace ws-1" "workspace delete-memory --workspace ws-1 --operator op-1"; do
    echo "### eidnara-host $cmd"; e "$HOSTBIN" $cmd 2>&1 | cut -c1-400
  done
  echo "### eidnara-host gateway --tools '<bind>'"; e timeout 20 "$HOSTBIN" gateway --tools "$BIND" 2>&1 | cut -c1-400
  for cmd in "daemon status" "daemon stop" "daemon start" "projects"; do
    echo "### eidnara $cmd"; e eidnara $cmd 2>&1 | cut -c1-400
  done
done
echo "@@ what stands under the first organization's HOME behind these runs"
ls -a "$S/acme" | tr '\n' ' '; echo; ls -a "$S/acme/.local/share" 2>/dev/null | tr '\n' ' '; echo
echo "@@ the first organization's daemon: $(as acme eidnara daemon status | head -2 | tr '\n' ' ')"
