#!/bin/bash
# Registers the tool mode in Claude Code for the project as the README's section gives it (seat h374, after seat
# h352's): bash cc-register.sh [<versions> [<principal>]]
source /data/tsw/tmp/h374.zWOxLu/rig/claude-env.sh
versions=${1:-[1]}; principal=${2:-me}; dir=${PROJ:-$S/proj}
bind='{"request_id":"launch","versions":'"$versions"',"workspace":"ws-1","principal":"'"$principal"'","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"'"$dir"'","existing_project":true}'
cd "$dir" || exit 9
timeout 60 claude mcp remove eidnara --scope local > /dev/null 2>&1
timeout 60 claude mcp add eidnara --scope local --env XDG_DATA_HOME="$S/d" -- "$HOSTBIN" gateway --tools "$bind" 2>&1 | head -1 | cut -c1-160
timeout 60 claude mcp get eidnara 2>&1 | sed -n 3p
