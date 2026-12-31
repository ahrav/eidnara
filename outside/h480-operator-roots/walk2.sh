#!/bin/bash
# walk2.sh: the gateway's two launches, each as the first organization, as the second, and under the slips.
. ~/research/outside/h480/rig.sh
BIND='{"request_id":"launch","versions":[1],"workspace":"ws-1","principal":"me","host_session":"tools-1","sources":["memory"],"operations":["find","read"]}'
for who in acme globex acme-as-globex acme-noxdg login; do
  run "$who" timeout 20 "$HOSTBIN" gateway --tools "$BIND"
  echo "### [$who] printf '{\"bind\":$BIND}\n' | eidnara-host gateway"
  printf '{"bind":%s}\n' "$BIND" | as "$who" timeout 20 "$HOSTBIN" gateway > $S/gw.out 2> $S/gw.err; st=$?
  echo "--- stdout ($(wc -c < $S/gw.out) bytes)"; cat $S/gw.out
  echo "--- stderr ($(wc -c < $S/gw.err) bytes)"; cat $S/gw.err
  echo "--- exit $st"
done
