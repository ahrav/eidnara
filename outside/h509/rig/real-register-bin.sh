#!/bin/bash
# Registers a server binary for projects of one lane by the README's line: bash real-register-bin.sh <lane> <binary> <n>...
# The binary is the installed one (the tip) or one of the seat's builds (a prototype, the lead's form).
export lane=$1; bin=$2; shift 2; export CC_MODEL=none
source /data/tsw/tmp/h509.sBC2w0/rig/real-env.sh
for n in "$@"; do
  P=$S/r/$lane/$n/tidepool; cd $P || exit 9
  bind='{"request_id":"launch","versions":[1,2],"workspace":"ws-'$lane'-'$n'","principal":"me","host_session":"tools-1","sources":["memory"],"operations":["find","read","write"],"directory":"'$P'","existing_project":true}'
  timeout 60 claude mcp add eidnara --scope local --env XDG_DATA_HOME="$XDG_DATA_HOME" -- "$bin" gateway --tools "$bind" > /dev/null 2>&1 || echo "add failed $n"
done
cd $S/r/$lane/$1/tidepool && timeout 60 claude mcp get eidnara | sed -n 2,4p | cut -c1-130
