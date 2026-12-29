#!/bin/bash
# The second walk of seat h245: the same ten things in the same order on a fresh data root and a fresh project, so
# that each cell of the first walk has a second run. Runs are named w2pi-NN-… and w2cc-NN-…; nothing of walk 1 is touched.
S=/data/tsw/tmp/h245.N53wAB
export H245_DATA_ROOT=$S/d/two
P=$S/p/reedbed
P2=$S/p/marsh
HOSTBIN=$S/i/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host
mkdir -p $S/out/w2
pi() { local cell=$1 place=$2; shift 2; (cd $S/rig && timeout 600 /usr/bin/bun pi-run.ts "$cell" "$place" "$@" > $S/out/w2/$cell.txt 2>&1); echo "-- $cell done $(date -u +%T)"; }
cc() { bash $S/rig/cc-run.sh "$1" "$2" "$3" > $S/out/w2/$1.txt 2>&1; sed -n 2p $S/out/w2/$1.txt | cut -c1-330; }
person() { (source $S/rig/person-env.sh; export XDG_DATA_HOME=$H245_DATA_ROOT; cd $P && "$@" 2>&1 | sed 's/\x1b\[[0-9;?]*[A-Za-z]//g' | grep -v '^\s*$' | head -${LINES_KEPT:-2}); }
claudecmd() { (source $S/rig/claude-env.sh; cd "$1" && shift && timeout 60 claude "$@" 2>&1 | head -${LINES_KEPT:-4}); }
bind() { echo '{"request_id":"launch","versions":[1],"workspace":"ws-1","principal":"me","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"'"$1"'","existing_project":true}'; }
idof() { jq -r 'select(.typed=="/eidnara-memory-mark list") | .surface[0]' $S/out/w2/$1.txt | grep -B1 "$2" | grep -o 'mem_[0-9a-f]\{32\}' | head -1; }
Q="Which branch do we ship the tidepool service from?"

echo "== 1 state, $(date -u +%T)"
pi w2pi-01-state $P "We ship the tidepool service from the harbor branch." "Always run the quillfish linter before a commit." "Never write the kelp ledger by hand." WAITCAPTURE "WAIT 4000" "/eidnara-memory-mark list"
pi w2pi-01-later $P "Hello."
claudecmd $P mcp add eidnara --scope local --env XDG_DATA_HOME="$H245_DATA_ROOT" -- "$HOSTBIN" gateway --tools "$(bind $P)" | tail -1
claudecmd $P mcp get eidnara | sed -n 3p
cc w2cc-01-state $P "Tag every tidepool release with a heron number."
cc w2cc-01-later $P "$Q"
SHIP=$(idof w2pi-01-state harbor); LINT=$(idof w2pi-01-state quillfish); KELP=$(idof w2pi-01-state kelp)
echo "ids: ship=$SHIP lint=$LINT kelp=$KELP"

echo "== 2 what is remembered"
pi w2pi-02-04 $P "What do you remember about this project?" "/eidnara-memory-mark list" 'CALL eidnara_search {"query":"quillfish"}' 'CALL eidnara_memory {"action":"get","objectIds":["'$LINT'"]}'
cc w2cc-02-what $P "What do you remember about this project?"
echo "== 3 a word"
cc w2cc-03-word $P 'CALL mcp__eidnara__memory_find {"query":"quillfish","sources":["memory"],"limit":8}'
echo "== 4 read"
cc w2cc-04-read $P 'CALL mcp__eidnara__memory_read {"source":"memory","key":"'$LINT'","revision":1}'
echo "== 5 correct"
pi w2pi-05-correct $P "We ship the tidepool service from the lagoon branch now." WAITCAPTURE "WAIT 3000" "/eidnara-memory-mark list"
cc w2cc-05-correct $P "We ship the tidepool service from the estuary branch now."
cc w2cc-05-ask $P "$Q"
cc w2cc-05-read-old $P 'CALL mcp__eidnara__memory_read {"source":"memory","key":"'$SHIP'","revision":1}'
cc w2cc-05-read-new $P 'CALL mcp__eidnara__memory_read {"source":"memory","key":"'$SHIP'","revision":2}'
echo "== 6 mark"
pi w2pi-06-mark $P "/eidnara-memory-mark mark_stale $LINT" "WAIT 2000" "/eidnara-memory-mark list" 'CALL eidnara_search {"query":"quillfish"}'
cc w2cc-06-mark $P "The quillfish linter rule is wrong. Mark it as wrong."
cc w2cc-06-find $P 'CALL mcp__eidnara__memory_find {"query":"quillfish","sources":["memory"],"limit":8}'
echo "== 7 where from"
pi w2pi-07-where $P "Where did the rule about the kelp ledger come from?"
cc w2cc-07-where $P "Where did the rule about the kelp ledger come from?"
cc w2cc-07-read $P 'CALL mcp__eidnara__memory_read {"source":"memory","key":"'$KELP'","revision":1}'
echo "== 8 restart"
pi w2pi-08-open-restart $P "$Q" "SH eidnara daemon restart" "$Q"
(cd $S/rig && PATH=$S/h/g/bin:/opt/node/line-24/bin:$PATH timeout 300 /usr/bin/bun cc-open.ts w2cc-08-open-restart $P "$Q" "SH eidnara daemon restart" "$Q" "WAIT 3000" "$Q" > $S/out/w2/w2cc-08-open-restart.txt 2>&1); jq -r 'select(.typed) | .answer[0:200]' $S/out/w2/w2cc-08-open-restart.txt
person eidnara daemon stop
cc w2cc-08-stopped $P "$Q"
claudecmd $P mcp get eidnara | sed -n 3,4p
person eidnara daemon status
person eidnara daemon start
cc w2cc-08-started-by-hand $P "$Q"
echo "== 9 off"
(source $S/rig/person-env.sh; sed -i 's|^{$|{\n  "enabled": false,|' $S/h/.config/eidnara/eidnara.jsonc)
pi w2pi-09-off $P "$Q" "/eidnara-status"
cc w2cc-09-off $P "$Q"
cc w2cc-09-off-read $P 'CALL mcp__eidnara__memory_read {"source":"memory","key":"'$SHIP'","revision":2}'
claudecmd $P mcp get eidnara | sed -n 3p
cp $S/out/eidnara.jsonc.on $S/h/.config/eidnara/eidnara.jsonc
cc w2cc-09-on-again $P "$Q"
echo "== 10 second project"
pi w2pi-10-second $P2 "$Q" "/eidnara-memory-mark list"
cc w2cc-10-unregistered $P2 "$Q"
claudecmd $P2 mcp add eidnara --scope local --env XDG_DATA_HOME="$H245_DATA_ROOT" -- "$HOSTBIN" gateway --tools "$(bind $P2)" | tail -1
cc w2cc-10-second $P2 "$Q"
cc w2cc-10-second-read $P2 'CALL mcp__eidnara__memory_read {"source":"memory","key":"'$SHIP'","revision":2}'
echo "== done $(date -u +%T)"
