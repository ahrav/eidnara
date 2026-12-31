#!/bin/bash
# h464 rig: the person's own `@file` at a real terminal (a pty of script(1)), then the same session goes on through the
# driver for the rest of the day (filler, wrapup, status), then the scan. usage: tui.sh p|o NAME 'TOP'
#   o: opencode's terminal; the person types "How many customers does @pf/NAME-i" , Tab, " hold?", Enter
#   p: pi @pf/NAME-i.csv "How many customers does this list hold?" at the shell, then /quit
S=/data/tsw/tmp/h464.uaNOgB
export PATH=/opt/node/line-24/bin:$PATH
U=$1; N=$2; TOP=$3; WAIT=${WAIT:-20000}
MODEL=amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0
case "$U" in p) ENV=$S/penv.sh; K=pi; DRV="bun $S/rig/pi-drive.ts";; o) ENV=$S/oenv.sh; K=opencode; DRV="bun $S/rig/oc-drive.ts";; esac
W=$S/$U/w
(cd $W && $ENV eidnara daemon stop > $S/run/$U$N.stop0 2>&1)
rm -rf $S/$U/d $S/$U/t $S/$U/k; mkdir -p $S/$U/t $S/$U/k $W/pf; mkdir -m 700 $S/$U/d
[ "$K" = pi ] && rm -rf $S/$U/h/.pi/agent/sessions
rm -f $W/pf/*.csv
printf 'id,customer,contact\n17,Harbor Supply Ltd,code %s\n18,Quay Bakery,code none\n' "zq${U}${N}i" > $W/pf/$N-i.csv
$S/rig/userfile.sh $U "$TOP"
cp $S/$U/c/eidnara/eidnara.jsonc $S/run/$U$N.userfile
(cd $W && $ENV eidnara doctor --harness $K > $S/run/$U$N.doctor0 2>&1)
cd $W
if [ "$K" = opencode ]; then
  (sleep 14; printf 'How many customers does @pf/%s-i' "$N"; sleep 4; printf '\t'; sleep 2; printf ' hold?'; sleep 2; printf '\r'; sleep 14; printf '\x03'; sleep 1; printf '\x03'; sleep 2) \
    | timeout 90 script -q -e -c "stty rows 50 cols 160; exec $ENV opencode -m $MODEL" $S/run/$U$N.typescript > /dev/null 2>&1
  SES=$($ENV opencode session list 2>/dev/null | grep -o 'ses_[A-Za-z0-9]*' | head -1)
  $ENV opencode export "$SES" > $S/run/$U$N.export.json 2>/dev/null
else
  (sleep 25; printf '/quit\r'; sleep 4) \
    | timeout 70 script -q -e -c "stty rows 50 cols 160; exec $ENV pi --model $MODEL --no-skills --no-themes --no-prompt-templates @pf/$N-i.csv 'How many customers does this list hold?'" $S/run/$U$N.typescript > /dev/null 2>&1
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
  {"cmd": "/eidnara-status"},
  {"wait": $WAIT}
]
JSON
else
cat > $S/run/$U$N.json <<JSON
[
$FILL  {"cmd": "eidnara-wrapup", "settle": 15000},
  {"say": "A line behind the wrapup."},
  {"cmd": "eidnara-status"},
  {"wait": $WAIT}
]
JSON
fi
(cd $S/rig && H348_SESSION="$SES" timeout 1200 $DRV $S/run/$U$N.json $S/run/$U$N > $S/run/$U$N.out 2>&1)
$S/rig/after.sh $U $N i
