#!/bin/bash
# Registers the tool mode in Claude Code for each project of one lane, by the README's line: bash real-register.sh <lane>
export lane=$1; export CC_MODEL=none
source /data/tsw/tmp/h509.sBC2w0/rig/real-env.sh
HOSTBIN=$S/i/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host
for n in $(seq 1 ${REG_LAST:-25}); do
  P=$S/r/$lane/$n/tidepool; cd $P || exit 9
  bind='{"request_id":"launch","versions":[1,2],"workspace":"ws-'$lane'-'$n'","principal":"me","host_session":"tools-1","sources":["memory"],"operations":["find","read","write"],"directory":"'$P'","existing_project":true}'
  timeout 60 claude mcp add eidnara --scope local --env XDG_DATA_HOME="$XDG_DATA_HOME" -- "$HOSTBIN" gateway --tools "$bind" > /dev/null 2>&1 || echo "add failed $n"
done
cd $S/r/$lane/1/tidepool && timeout 60 claude mcp get eidnara | sed -n 2,3p
