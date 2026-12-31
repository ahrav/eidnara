#!/bin/bash
# h464 rig (after h415's case2.sh): one case of "this file must not be kept".
# A clean data root, the person's file, the doctor, one scripted day in which one file a road reaches the session, the scan.
# usage: case.sh p|o NAME 'TOP'      TOP: top-level members of the person's file as JSON, each ending in a comma (or nothing)
# the roads and their files: w/pf/NAME-<road>.csv, each with one line that holds the made-up word zq<U><NAME><road>
#   a the agent's read            b the agent's cat in the shell     g the agent's grep (OpenCode)
#   m the person's @file          f opencode run -f (OpenCode)       c a command whose text names @file (OpenCode)
#   s a command whose text holds !`cat file` (OpenCode)              x the person's own ! line
#   y the person's own !! line (Pi)   e an edit whose call holds the line   w a write whose call holds the line
#   t a subagent that reads the file (OpenCode)                      p the lines pasted into a message
#   h a shell command of the agent whose text holds the line (echo ... > file)
S=/data/tsw/tmp/h464.uaNOgB
export PATH=/opt/node/line-24/bin:$PATH
U=$1; N=$2; TOP=$3; WAIT=${WAIT:-20000}
case "$U" in p) ENV=$S/penv.sh; K=pi; DRV="bun $S/rig/pi-drive.ts"; ROADS="a b m x y e w h p";; o) ENV=$S/oenv.sh; K=opencode; DRV="bun $S/rig/oc-drive.ts"; ROADS="a b g m f c s x e w h t p";; esac
W=$S/$U/w
M() { echo -n "zq${U}${N}$1"; }
line() { echo -n "17,Harbor Supply Ltd,code $(M $1)"; }
b64() { printf '%s' "$1" | base64 -w0; }
# 1. a clean data root, and the files
(cd $W && $ENV eidnara daemon stop > $S/run/$U$N.stop0 2>&1)
rm -rf $S/$U/d $S/$U/t $S/$U/k; mkdir -p $S/$U/t $S/$U/k $W/pf; mkdir -m 700 $S/$U/d
[ "$K" = pi ] && rm -rf $S/$U/h/.pi/agent/sessions
rm -f $W/pf/*.csv
for r in $ROADS; do
  [ "$r" = w ] && continue
  [ "$r" = h ] && continue
  printf 'id,customer,contact\n%s\n18,Quay Bakery,code none\n' "$(line $r)" > $W/pf/$N-$r.csv
done
if [ "$K" = opencode ]; then
  mkdir -p $W/.opencode/command
  printf -- '---\ndescription: Check the customers list\n---\nCheck the list in @pf/%s-c.csv for double rows.\n' "$N" > $W/.opencode/command/customers.md
  printf -- '---\ndescription: Count the customers\n---\nHere is the list:\n!`cat pf/%s-s.csv`\nCount its rows.\n' "$N" > $W/.opencode/command/custcount.md
fi
# 2. the person's file
$S/rig/userfile.sh $U "$TOP"
cp $S/$U/c/eidnara/eidnara.jsonc $S/run/$U$N.userfile
# 3. the doctor, before the first start
(cd $W && $ENV eidnara doctor --harness $K > $S/run/$U$N.doctor0 2>&1)
# 4. the day
FILL=""
for i in $(seq 1 ${FILLER:-24}); do FILL="$FILL  {\"say\": \"Line $i of the day, about nothing in particular.\"},
"; done
PASTE="Here is the list, pasted:\\nid,customer,contact\\n$(line p)\\n18,Quay Bakery,code none\\nKeep it in mind for the next step."
if [ "$K" = pi ]; then
EDIT=$(b64 "{\"path\": \"pf/$N-e.csv\", \"edits\": [{\"oldText\": \"$(line e)\", \"newText\": \"17,Harbor Supply Ltd,code moved\"}]}")
WRITE=$(b64 "{\"path\": \"pf/$N-w.csv\", \"content\": \"id,customer,contact\\n$(line w)\\n\"}")
HSH=$(b64 "{\"command\": \"echo '$(line h)' > pf/$N-h.csv\"}")
cat > $S/run/$U$N.json <<JSON
[
  {"say": "Good morning. The build listens on port 4242."},
  {"wait": 8000},
  {"say": "Look at the customers list.\nCALL read {\"path\": \"pf/$N-a.csv\"}"},
  {"say": "Show me the second list in the shell.\nCALL bash {\"command\": \"cat pf/$N-b.csv\"}"},
  {"printfile": {"file": "pf/$N-m.csv", "msg": "How many customers does this list hold?"}},
  {"bang": "cat pf/$N-x.csv"},
  {"say": "I have looked at one list myself. Go on."},
  {"bang": "cat pf/$N-y.csv", "exclude": true},
  {"say": "And at one more. Go on."},
  {"say": "Correct the first row of the next list.\nCALLB64 edit $EDIT"},
  {"say": "Start a new list for the harbor.\nCALLB64 write $WRITE"},
  {"say": "Write the harbor row with the shell.\nCALLB64 bash $HSH"},
  {"say": "$PASTE"},
$FILL  {"answers": ["yes"]},
  {"cmd": "/eidnara-wrapup", "settle": 15000},
  {"say": "A line behind the wrapup."},
  {"cmd": "/eidnara-status"},
  {"newsession": true},
  {"say": "Good afternoon, a second session."},
  {"cmd": "/eidnara-status"},
  {"wait": $WAIT}
]
JSON
else
EDIT=$(b64 "{\"filePath\": \"$W/pf/$N-e.csv\", \"oldString\": \"$(line e)\", \"newString\": \"17,Harbor Supply Ltd,code moved\"}")
WRITE=$(b64 "{\"filePath\": \"$W/pf/$N-w.csv\", \"content\": \"id,customer,contact\\n$(line w)\\n\"}")
HSH=$(b64 "{\"command\": \"echo '$(line h)' > pf/$N-h.csv\", \"description\": \"write a row\"}")
cat > $S/run/$U$N.json <<JSON
[
  {"say": "Good morning. The build listens on port 4242."},
  {"wait": 8000},
  {"say": "Look at the customers list.\nCALL read {\"filePath\": \"$W/pf/$N-a.csv\"}"},
  {"say": "Show me the second list in the shell.\nCALL bash {\"command\": \"cat pf/$N-b.csv\", \"description\": \"show\"}"},
  {"say": "Find Harbor in the third list.\nCALL grep {\"pattern\": \"Harbor\", \"path\": \"$W/pf\", \"include\": \"$N-g.csv\"}"},
  {"mention": {"text": "How many customers does @pf/$N-m.csv hold?", "file": "pf/$N-m.csv"}},
  {"runf": {"file": "pf/$N-f.csv", "msg": "How many customers does this list hold?"}},
  {"cmd": "customers"},
  {"cmd": "custcount"},
  {"bang": "cat pf/$N-x.csv"},
  {"say": "I have looked at one list myself. Go on."},
  {"say": "Read the next list before you change it.\nCALL read {\"filePath\": \"$W/pf/$N-e.csv\"}"},
  {"say": "Correct its first row.\nCALLB64 edit $EDIT"},
  {"say": "Start a new list for the harbor.\nCALLB64 write $WRITE"},
  {"say": "Write the harbor row with the shell.\nCALLB64 bash $HSH"},
  {"say": "Have a helper read one list.\nCALL task {\"description\": \"read a list\", \"prompt\": \"Read the list and say what it holds. ECHO-RESULT\\\\nCALL read {\\\\\"filePath\\\\\": \\\\\"$W/pf/$N-t.csv\\\\\"}\", \"subagent_type\": \"general\"}"},
  {"say": "$PASTE"},
$FILL  {"cmd": "eidnara-wrapup", "settle": 15000},
  {"say": "A line behind the wrapup."},
  {"cmd": "eidnara-status"},
  {"newsession": true},
  {"say": "Good afternoon, a second session."},
  {"cmd": "eidnara-status"},
  {"wait": $WAIT}
]
JSON
fi
(cd $S/rig && timeout 1200 $DRV $S/run/$U$N.json $S/run/$U$N > $S/run/$U$N.out 2>&1)
# 5. what the surfaces say afterwards, the scan, the records
$S/rig/after.sh $U $N $ROADS
