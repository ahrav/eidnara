#!/bin/bash
# Registers the tool mode in Claude Code for the project as the README's section gives it (seat h352):
#   bash cc-register.sh <eidnara-host> <opening chars or 0> [<versions> [<principal>]]
# With a number above 0 the registration also sets the prototype's variable for the server.
source /data/tsw/tmp/h352.c4lbc3/rig/claude-env.sh
bin=$1; opening=$2; versions=${3:-[1]}; principal=${4:-me}; dir=${PROJ:-$S/proj}
bind='{"request_id":"launch","versions":'"$versions"',"workspace":"ws-1","principal":"'"$principal"'","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"'"$dir"'","existing_project":true}'
cd "$dir" || exit 9
timeout 60 claude mcp remove eidnara --scope local > /dev/null 2>&1
if [ "$opening" -gt 0 ]; then
  timeout 60 claude mcp add eidnara --scope local --env XDG_DATA_HOME="$S/d" --env EIDNARA_TOOLS_OPENING_CHARS="$opening" ${FROM:+--env EIDNARA_TOOLS_OPENING_FROM=$FROM} -- "$bin" gateway --tools "$bind" 2>&1 | head -1 | cut -c1-120
else
  timeout 60 claude mcp add eidnara --scope local --env XDG_DATA_HOME="$S/d" -- "$bin" gateway --tools "$bind" 2>&1 | head -1 | cut -c1-120
fi
timeout 60 claude mcp get eidnara 2>&1 | sed -n 3p
