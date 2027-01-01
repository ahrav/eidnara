#!/bin/bash
# Registers the prototype's server (seat h509's change to tools.rs, built from the branch) for the projects of one
# prototype lane, by the README's line with that binary in the place of the installed one: bash real-register-proto.sh <lane>
export lane=$1; export CC_MODEL=none
source /data/tsw/tmp/h509.sBC2w0/rig/real-env.sh
HOSTBIN=$S/proto/eidnara-host
for n in 11 12 13 14 15 21 22 23 24 25; do
  P=$S/r/$lane/$n/tidepool; cd $P || exit 9
  bind='{"request_id":"launch","versions":[1,2],"workspace":"ws-'$lane'-'$n'","principal":"me","host_session":"tools-1","sources":["memory"],"operations":["find","read","write"],"directory":"'$P'","existing_project":true}'
  timeout 60 claude mcp add eidnara --scope local --env XDG_DATA_HOME="$XDG_DATA_HOME" -- "$HOSTBIN" gateway --tools "$bind" > /dev/null 2>&1 || echo "add failed $n"
done
cd $S/r/$lane/11/tidepool && timeout 60 claude mcp get eidnara | sed -n 2,4p | cut -c1-120
