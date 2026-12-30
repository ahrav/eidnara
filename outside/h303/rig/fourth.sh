#!/bin/bash
# The fourth pair of persons of seat h303 (source capture on, for the waits): install, setup, the switch, the ten sessions.
S=/data/tsw/tmp/h303.0aRkP9
p=$1
bash $S/rig/install.sh $p > $S/out/install-$p.log 2>&1
bash $S/rig/setup.sh $p > $S/out/setup-run-$p.log 2>&1
/usr/bin/bun -e 'const fs=require("fs"); const f=process.argv[1]; const c=JSON.parse(fs.readFileSync(f,"utf8")); c.source_capture={enabled:true}; fs.writeFileSync(f, JSON.stringify(c,null,2)+"\n");' $S/$p/.config/eidnara/eidnara.jsonc
cd $S/rig && /usr/bin/bun talk.ts $p > $S/out/talk-run-$p.log 2>&1
/usr/bin/bun scan.ts $p base > $S/out/scan-run-$p-base.log 2>&1
echo "FOURTH-DONE $p $(date -u +%T)" >> $S/out/second-$p.log
