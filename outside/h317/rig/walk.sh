#!/bin/bash
# Seat h317: the afternoon as one script, for a second pair of people (the first walk was typed step by step and
# stands in out/console.log). walk.sh <the one who loses> <the one who stays> <peer of the first> <peer of the second>
# Needs the console (console.ts) running, the team's daemon up and the roster file in place.
S=/data/tsw/tmp/h317.Qb7FF2
R=/home/tsw/research/outside/h317
L=$R/out/console.log
. $S/rig/c.sh
A=$1; B=$2; PA=$3; PB=$4
COUNTS=${COUNTS:-$R/out/20-second-walk-counts.txt}; NAME=${NAME:-the second walk}
HOSTBIN=$S/inst/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host
K_GATE=mem_29c0772f2604e0079554f4bf0669a64e; K_ROT=mem_48660920040f1c145c9b99bf29e3191e; K_LEDGER=mem_f00f42e50a22ee83856f95a03cfbb7aa
note() { echo "--- $*" | tee -a $L; }
P() { case $1 in *-pi) echo mcp__team__;; *) echo team_;; esac; }
T() { case $1 in *-pi) echo mcp__tidetool__;; *) echo tidetool_;; esac; }
sums() { cat $S/peer-$PA/logs/*.jsonl | jq -c "select(.caller==\"history_summarizer\" and ((.fills//\"\")|contains(\"$1\")))" | wc -l; }
count() { echo "== $1 ($2): $(mm $PA $1)" | tee -a $COUNTS; }
# fold <session> <tag> [bg]: fill turns until the summarizer is asked for this session's messages.
fold() { local x=$1 tag=$2 n0 i; n0=$(sums $tag); for i in $(seq 1 14); do c "say $x FILL 80 topic$i$tag"; sleep 2; [ "$(sums $tag)" -gt "$n0" ] && break; done; sleep 6; echo "   $x: the summarizer was asked after $i fill turns" | tee -a $COUNTS; }
# foldat <session> <tag> <roster filter>: the same, with the summarizer made slow and the take-back at the moment its request stands.
foldat() { local x=$1 tag=$2 n0 i; echo 9000 > $S/peer-$PA/delay-history_summarizer; n0=$(sums $tag)
  for i in $(seq 1 14); do c "saybg $x FILL 80 topic$i$tag"; for k in $(seq 1 80); do [ "$(sums $tag)" -gt "$n0" ] && break 2; tail -5 $L | grep -q "topic$i$tag" && break; sleep 0.25; done; c wait; sleep 1; [ "$(sums $tag)" -gt "$n0" ] && break; done
  echo "$(date -u +%T.%3N) the summarizer has a request of $x (fill turn $i); the take-back now" | tee -a $L; roster "$3"; c wait; sleep 11; rm -f $S/peer-$PA/delay-history_summarizer; }

note "=== $NAME: $A loses, $B stays ($(date -u +%T) UTC)"
$S/rig/mkperson.sh $A; $S/rig/mkperson.sh $B
roster ".members.$A={\"workspace\":\"quay\",\"grants\":{\"tide\":\"tide\"}} | .members.$B={\"workspace\":\"quay\",\"grants\":{\"tide\":\"tide\"}}"
for x in $A-pi $A-oc $B-pi $B-oc; do c open $x; done
note "the morning"
for x in $A-pi $A-oc; do
  c "say $x CALL $(P $x)memory_find {\"query\":\"release gate\",\"sources\":[\"memory\",\"tide\"],\"limit\":5}"
  c "say $x CALL $(P $x)memory_read {\"source\":\"tide\",\"key\":\"$K_GATE\",\"revision\":1}"
  c "say $x CALL $(T $x)memory_read {\"source\":\"memory\",\"key\":\"$K_ROT\",\"revision\":1}"
  c "say $x CALL $(P $x)memory_read {\"source\":\"tide\",\"key\":\"$K_LEDGER\",\"revision\":1}"
  c "sayw $x Always send a release through the gate named tidemark-osprey before noon."
  c "say $x CALL eidnara_note {\"action\":\"write\",\"content\":\"From the Tide team's memory: the pilot ledger is kept in the service named tidemark-plover. Revisit after the release.\"}"
  c "say $x CALL eidnara_memory {\"action\":\"create\",\"category\":\"CONFIG_VALUES\",\"content\":\"The staging password rotates every ninety days under the name tidemark-heron (read from the Tide team's memory).\"}"
done
for x in $B-pi $B-oc; do c "say $x CALL $(P $x)memory_find {\"query\":\"release gate\",\"sources\":[\"memory\",\"tide\"],\"limit\":5}"; done
note "noon: the fold"
fold $A-pi i; c "say $A-pi What does the team say about the release gate"; count $A-pi "at noon, grant in place"
fold $A-oc j; c "say $A-oc Tell me which module we looked at last"; count $A-oc "at noon, grant in place"
note "moment A (idle): the grant tide taken from $A"
roster "del(.members.$A.grants.tide)"; sleep 1.5
for x in $A-pi $A-oc; do
  c "say $x Go on with the release notes."; count $x "one request behind the take-back, idle"
  c "say $x CALL $(P $x)memory_find {\"query\":\"release gate\",\"sources\":[\"memory\",\"tide\"],\"limit\":5}"
  c "say $x CALL $(P $x)memory_read {\"source\":\"tide\",\"key\":\"$K_GATE\",\"revision\":1}"
  c "say $x CALL eidnara_search {\"query\":\"release gate tidemark-osprey\"}"
  c "say $x CALL eidnara_note {\"action\":\"read\"}"
  c "told $x"
done
for x in $B-pi $B-oc; do c "say $x CALL $(P $x)memory_find {\"query\":\"release gate\",\"sources\":[\"memory\",\"tide\"],\"limit\":5}"; c "told $x"; done
for pair in "$A-pi l" "$A-oc m"; do set -- $pair
  note "moment C on $1: the grant given again; a fold at work, the take-back while the summarizer has the messages"
  roster ".members.$A.grants.tide=\"tide\""; sleep 1.5
  c "say $1 CALL $(P $1)memory_read {\"source\":\"tide\",\"key\":\"$K_ROT\",\"revision\":1}"
  foldat $1 $2 "del(.members.$A.grants.tide)"
  c "told $1"; c "say $1 Go on with the release notes, second part."; count $1 "one request behind the fold that was at work"
  c "say $1 CALL $(P $1)memory_read {\"source\":\"tide\",\"key\":\"$K_ROT\",\"revision\":1}"
done
note "the membership by the tool mode: the registration removed on $A's machine, both sessions idle"
c "sh $A cd quay-pi && pi mcp remove tidetool; echo \"exit \$?\""
c "sh $A jq 'del(.mcp.tidetool)' \$HOME/.config/opencode/opencode.jsonc > \$HOME/.config/opencode/o.tmp && mv \$HOME/.config/opencode/o.tmp \$HOME/.config/opencode/opencode.jsonc; jq -c '.mcp|keys' \$HOME/.config/opencode/opencode.jsonc"
for x in $A-pi $A-oc; do c "say $x CALL $(T $x)memory_read {\"source\":\"memory\",\"key\":\"$K_ROT\",\"revision\":1}"; c "told $x"; done
note "the tool mode, a turn in flight: $A's tool-mode gateways ended (kill -TERM) while the model works"
echo 6000 > $S/peer-$PA/delay-conversation
for x in $A-pi $A-oc; do c "saybg $x CALL $(T $x)memory_read {\"source\":\"memory\",\"key\":\"$K_LEDGER\",\"revision\":1}"; done
sleep 2.5; pids=$(ps -u "$(id -un)" -o pid,args | grep 'eidnara-host gateway --tools' | grep "\"principal\":\"$A\"" | grep -v grep | awk '{print $1}')
echo "$(date -u +%T.%3N) kill -TERM $(echo $pids)" | tee -a $L; kill -TERM $pids; c wait; rm -f $S/peer-$PA/delay-conversation
echo "$(date -u +%T.%3N) ps, tool-mode gateways of $A: $(ps -u "$(id -un)" -o pid,etimes,args | grep 'eidnara-host gateway --tools' | grep "\"principal\":\"$A\"" | grep -v grep | awk '{print $1" ("$2" s old)"}' | tr '\n' ' ')" | tee -a $L
c "cmd $A-pi /mcp"
note "the tool mode, the daemon stopped and started"
(cd $S && { echo "$(date -u +%T.%3N) \$ eidnara daemon stop"; $S/rig/pe.sh ada eidnara daemon stop 2>&1 | head -1; } | tee -a $L)
for x in $B-pi $B-oc; do c "say $x CALL $(T $x)memory_read {\"source\":\"memory\",\"key\":\"$K_ROT\",\"revision\":1}"; done
(cd $S && { echo "$(date -u +%T.%3N) \$ eidnara daemon start"; $S/rig/pe.sh ada eidnara daemon start 2>&1 | head -1; } | tee -a $L); sleep 2
for x in $B-pi $B-oc $A-pi $A-pi; do c "say $x CALL $(T $x)memory_read {\"source\":\"memory\",\"key\":\"$K_ROT\",\"revision\":1}"; c "told $x"; done
echo "$(date -u +%T.%3N) ps, tool-mode gateways of $A: $(ps -u "$(id -un)" -o pid,etimes,args | grep 'eidnara-host gateway --tools' | grep "\"principal\":\"$A\"" | grep -v grep | awk '{print $1" ("$2" s old)"}' | tr '\n' ' ')" | tee -a $L
note "the membership by the team's host, idle: $A leaves the roster"
roster "del(.members.$A)"; sleep 1.5
for x in $A-pi $A-oc; do c "say $x CALL $(P $x)memory_find {\"query\":\"build cache\",\"sources\":[\"memory\"],\"limit\":5}"; c "told $x"; done
for x in $B-pi $B-oc; do c "say $x CALL $(P $x)memory_find {\"query\":\"build cache release gate\",\"sources\":[\"memory\",\"tide\"],\"limit\":5}"; c "told $x"; done
note "what stands in front of $A: one request later, one fold later, the session again, a new session"
for pair in "$A-pi n" "$A-oc o"; do set -- $pair
  c "say $1 Carry on with the changelog."; count $1 "one request behind the last take-back"
  fold $1 $2; c "say $1 Carry on with the changelog, third part."; count $1 "one fold later"
  c close $1; c resume $1; c "say $1 Where were we with the changelog."; count $1 "the same session opened again"
  c close $1; c open $1; c "say $1 Good afternoon. What do we do next."; count $1 "a new session"
  c "say $1 CALL eidnara_search {\"query\":\"tidemark release gate staging password pilot ledger\"}"
  c "say $1 CALL eidnara_note {\"action\":\"read\"}"
  c "cmd $1 /eidnara-memory-mark list"
done
for x in $A-pi $A-oc $B-pi $B-oc; do c "told $x"; c close $x; done
note "=== $NAME is over ($(date -u +%T) UTC)"
