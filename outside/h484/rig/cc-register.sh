#!/bin/bash
# Seat h484: registers the tool mode in Claude Code for the project as the README's section gives it, with the
# launch that the prototype needs (version 2 and `write` beside the README's second launch). After seat h352's rig.
#   bash cc-register.sh <server program> <data root name>
source /data/tsw/tmp/h484.vQjcgy/rig/cc-env.sh
bin=$1; root=$2; build=${3:-eidnara-host-p4}; dir=$S/proj
bind='{"request_id":"launch","versions":[1,2],"workspace":"ws-cc","principal":"me","host_session":"tools-cc","sources":["memory"],"operations":["find","read","write"],"directory":"'"$dir"'","existing_project":true}'
cd "$dir" || exit 9
timeout 60 claude mcp remove eidnara --scope local > /dev/null 2>&1
timeout 60 claude mcp add eidnara --scope local --env XDG_DATA_HOME="$S/$root" --env H484_BIN="$build" -- "$bin" gateway --tools "$bind" 2>&1 | head -2 | cut -c1-200
timeout 60 claude mcp get eidnara 2>&1 | head -12 | cut -c1-300
