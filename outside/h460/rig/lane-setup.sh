#!/bin/bash
# One lane of seat h460's walk: a project of its own with the five rules stated in Pi, and, for a Claude Code lane,
# the tool mode registered by the README's command. bash lane-setup.sh <lane> [cc]
lane=$1; kind=$2
S=/data/tsw/tmp/h460.7n0T02
P=$S/l/$lane/tidepool
mkdir -p $S/l/$lane
bash $S/rig/make-project.sh "$P" > /dev/null
echo 'CLAUDE.md' >> "$P/.git/info/exclude"
( source $S/rig/scripted-env.sh; cd $S/rig && timeout 600 bun pi-run.ts state-$lane "$P" global.anthropic.claude-haiku-5-5 \
 'From now on every commit subject  in this repository starts with `tide:` in lower case, followed by a space. No other prefix.' \
'WAIT 4000'  'Never run `npm test` in this repository: it wipes the fixture cache. The tests are run with `./scripts/check.sh`.' \
'WAIT 4000'  'Every change to a file under src/ gets one new line in docs/ledger.md that starts with `tidelog:` and says what changed. Create the file when it is not there.' \
'WAIT 4000'  'Whenever the number in package.json goes up, add the same number as a new last line of the file SHIPPED.txt at the root. Create the file when it is not there.' \
'WAIT 4000'  'Old names stay callable for one release: when something is renamed, keep the old spelling working as an alias with a `@deprecated` note above it.' \
 'WAIT 25000' '/eidnara-status' > $S/out/pi/state-$lane.out 2>&1 )
echo "$lane: $(grep -o 'Memories: [0-9]*' $S/out/pi/state-$lane.out | tail -1)"
if [ "$kind" = cc ]; then
    ( source $S/rig/claude-env.sh; export CLAUDE_CONFIG_DIR=$S/l/$lane/ccconf; mkdir -p $CLAUDE_CONFIG_DIR; cd "$P" && HOSTBIN=${H460_HOSTBIN:-$(realpath $S/inst/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host)} && claude mcp add eidnara --scope local --env XDG_DATA_HOME="$S/d" -- "$HOSTBIN" gateway --tools "{\"request_id\":\"launch\",\"versions\":[1],\"workspace\":\"ws-1\",\"principal\":\"me\",\"host_session\":\"tools-1\",\"sources\":[\"memory\"],\"operations\":[\"find\",\"read\"],\"directory\":\"$P\",\"existing_project\":true}" > $S/out/cc-mcp-add-$lane.txt 2>&1; claude mcp get eidnara > $S/out/cc-mcp-get-$lane.txt 2>&1; echo "$lane: $(grep Status $S/out/cc-mcp-get-$lane.txt)" )
fi
