#!/bin/bash
# h464 rig: as tui.sh, with a file whose line reads like a fact of the project. The scripted capture model quotes the
# sentence "Harbor Supply pays within ${DAYS} days." from each message of the user that holds it (peer.ts), as a model that
# reads a message for memory may; the person never types it. Then: is it a memory, and is a later session given it?
# usage: tui2.sh p|o NAME 'TOP'
S=/data/tsw/tmp/h464.uaNOgB
export PATH=/opt/node/line-24/bin:$PATH
U=$1; N=$2; TOP=$3; WAIT=${WAIT:-20000}; DAYS=${DAYS:-31}
MODEL=amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0
case "$U" in p) ENV=$S/penv.sh; K=pi; DRV="bun $S/rig/pi-drive.ts";; o) ENV=$S/oenv.sh; K=opencode; DRV="bun $S/rig/oc-drive.ts";; esac
W=$S/$U/w
(cd $W && $ENV eidnara daemon stop > $S/run/$U$N.stop0 2>&1)
rm -rf $S/$U/d $S/$U/t $S/$U/k; mkdir -p $S/$U/t $S/$U/k $W/pf; mkdir -m 700 $S/$U/d
[ "$K" = pi ] && rm -rf $S/$U/h/.pi/agent/sessions
rm -f $W/pf/*.csv $W/pf/*.md
printf "# Customers\n\nHarbor Supply pays within %s days.\n\nTheir contact code is %s.\n" "$DAYS" "zq${U}${N}i" > $W/pf/$N-i.md
$S/rig/userfile.sh $U "$TOP"
cp $S/$U/c/eidnara/eidnara.jsonc $S/run/$U$N.userfile
(cd $W && $ENV eidnara doctor --harness $K > $S/run/$U$N.doctor0 2>&1)
cd $W
if [ "$K" = opencode ]; then
  (sleep 14; printf 'What do we know from @pf/%s-i' "$N"; sleep 4; printf '\t'; sleep 2; printf ' so far?'; sleep 2; printf '\r'; sleep 14; printf '\x03'; sleep 1; printf '\x03'; sleep 2) \
    | timeout 90 script -q -e -c "stty rows 50 cols 160; exec $ENV opencode -m $MODEL" $S/run/$U$N.typescript > /dev/null 2>&1
  SES=$($ENV opencode session list 2>/dev/null | grep -o 'ses_[A-Za-z0-9]*' | head -1)
  $ENV opencode export "$SES" > $S/run/$U$N.export.json 2>/dev/null
else
  (sleep 25; printf '/quit\r'; sleep 4) \
    | timeout 70 script -q -e -c "stty rows 50 cols 160; exec $ENV pi --model $MODEL --no-skills --no-themes --no-prompt-templates @pf/$N-i.md 'What do we know from these notes so far?'" $S/run/$U$N.typescript > /dev/null 2>&1
  SES=$(ls -t $S/$U/h/.pi/agent/sessions/*/*.jsonl 2>/dev/null | head -1)
  cp "$SES" $S/run/$U$N.session.jsonl 2>/dev/null
fi
echo "session: $SES" > $S/run/$U$N.tui
FILL=""
for i in $(seq 1 ${FILLER:-24}); do FILL="$FILL  {\"say\": \"Line $i of the day, about nothing in particular.\"},
"; done
if [ "$K" = pi ]; then
cat > $S/run/$U$N.json <<JSON
[
$FILL  {"answers": ["yes"]},
  {"cmd": "/eidnara-wrapup", "settle": 15000},
  {"say": "A line behind the wrapup."},
  {"cmd": "/eidnara-memory-mark list", "settle": 5000},
  {"cmd": "/eidnara-status"},
  {"newsession": true},
  {"say": "Good afternoon, a second session."},
  {"say": "What do we know about Harbor Supply?\nCALL eidnara_search {\"query\": \"Harbor Supply pays\"}"},
  {"cmd": "/eidnara-memory-mark list", "settle": 5000},
  {"cmd": "/eidnara-status"},
  {"wait": $WAIT}
]
JSON
else
cat > $S/run/$U$N.json <<JSON
[
$FILL  {"cmd": "eidnara-wrapup", "settle": 15000},
  {"say": "A line behind the wrapup."},
  {"cmd": "eidnara-memory-mark", "args": "list", "settle": 5000},
  {"cmd": "eidnara-status"},
  {"newsession": true},
  {"say": "Good afternoon, a second session."},
  {"say": "What do we know about Harbor Supply?\nCALL eidnara_search {\"query\": \"Harbor Supply pays\"}"},
  {"cmd": "eidnara-memory-mark", "args": "list", "settle": 5000},
  {"cmd": "eidnara-status"},
  {"wait": $WAIT}
]
JSON
fi
(cd $S/rig && H348_SESSION="$SES" timeout 1200 $DRV $S/run/$U$N.json $S/run/$U$N > $S/run/$U$N.out 2>&1)
$S/rig/after.sh $U $N i
# the sentence of the file: where it stands, and which requests hold it
{
  echo "== the sentence 'Harbor Supply pays within ${DAYS} days': files under the data root"
  grep -rlaF -- "Harbor Supply pays within ${DAYS} days" $S/$U/d 2>/dev/null | sed "s|$S/$U/d/||"
  echo "== rows (the store copied behind the daemon's stop):"
  rm -rf $S/tmpstore.$U$N; mkdir -p $S/tmpstore.$U$N; cp -r $S/$U/d/eidnara $S/tmpstore.$U$N/ 2>/dev/null
  (cd $S/rig && bun $S/rig/rows.ts $S/tmpstore.$U$N/eidnara "Harbor Supply pays within ${DAYS} days" show 2>&1 | cut -c1-600)
  echo "== model requests that hold it, by caller:"
  (cd $S/rig && bun $S/rig/peerscan.ts $S/rig/peer.jsonl "zq${U}${N}i")
  rm -rf $S/tmpstore.$U$N
} > $S/run/$U$N.sentence 2>&1
