#!/bin/bash
# finish-oc.sh: the second OpenCode turn an hour behind the first on r20 (no summarizer model, 21 days), the queue's
# rows, the daemon's own shutdown and a scan of the stopped copy.
S=/data/tsw/tmp/h187.vKv03H
cd /home/tsw/research/outside/lab && ./run-step.sh u w03 w03-later-hour-oc.ts 120 100 >/dev/null
echo "=== lab u, root r20, $(date -u +%H:%M:%S) UTC"
/opt/node/line-24/bin/node -e 'const j=JSON.parse(require("fs").readFileSync(process.argv[1],"utf8"));if(!j.ok)console.log(String(j.error).slice(0,400));else console.log(j.result.session,j.result.at,"\n"+j.result.memory)' $S/lab-u/out/w03.ts.json
echo "--- queue rows, daemon running"
sqlite3 -readonly $S/r20/d/eidnara/context/store.db "select harness, role, substr(text,1,62), attempts, coalesce(last_error,'-'), case when abandoned_at_ms is null then '-' else datetime(abandoned_at_ms/1000,'unixepoch') end, datetime(created_at_ms/1000,'unixepoch') from memory_capture_jobs where commit_seq is null;"
grep -a -i -E "captured turns|clock moved" $S/r20/d/eidnara/direct-host.log | tail -2 | cut -c1-200
grep -a -i -E "gave up" /data/tsw/tmp/eidnara-1001/opencode/eidnara.log | tail -1 | cut -c1-420
(cd /home/tsw/research/outside/lab && ./run-step.sh u zz zz-stop.ts 60 100 | tr -d '\n' | cut -c1-90; echo)
D=$S/r20-stopped/eidnara/context/store.db
echo "--- stopped copy: raw copies of h187unreadoc00[01] in store.db: $(grep -a -o -E 'h187unreadoc00[01]' $D | wc -l); rows with text: $(sqlite3 -readonly $D "select count(*) from memory_capture_jobs where text like '%h187unreadoc00%';"); tags rows: $(sqlite3 -readonly $D "select count(*) from tags;")"
