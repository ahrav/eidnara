#!/bin/bash
# hour-scan.sh LAB ROOT STEP WORDS: what the second later session was shown (lab step STEP), the capture queue's rows
# while the daemon runs, then the daemon's own shutdown and a scan of the stopped copy for WORDS (a grep -E pattern).
S=/data/tsw/tmp/h187.vKv03H
lab=$1; root=$2; step=$3; words=$4
echo "=== lab $lab, root $root, $(date -u +%H:%M:%S) UTC"
/opt/node/line-24/bin/node -e 'const j=JSON.parse(require("fs").readFileSync(process.argv[1],"utf8"));if(!j.ok)console.log(j.error);else{console.log(j.result.sessionId,j.result.at);for(const s of j.result.said){const t=s.startsWith("[notify info] ## Eidnara Status")?s.split("\n").filter(l=>l.startsWith("**Memory")).join("\n"):s.startsWith("[notify info] ## Eidnara Memory")?s.slice(0,200):s;if(!t.startsWith("[status eidnara]"))console.log(t.slice(0,1500))}}' $S/lab-$lab/out/$step.ts.json
echo "--- queue rows, daemon running"
sqlite3 -readonly $S/$root/d/eidnara/context/store.db "select harness, role, substr(text,1,62), attempts, coalesce(last_error,'-'), case when abandoned_at_ms is null then '-' else datetime(abandoned_at_ms/1000,'unixepoch') end, datetime(created_at_ms/1000,'unixepoch') from memory_capture_jobs where commit_seq is null;"
echo "raw, running: store.db=$(grep -a -o -E "$words" $S/$root/d/eidnara/context/store.db | wc -l) wal=$(grep -a -o -E "$words" $S/$root/d/eidnara/context/store.db-wal 2>/dev/null | wc -l)"
grep -a -i -E "captured turns|clock moved" $S/$root/d/eidnara/direct-host.log | tail -3 | cut -c1-240
(cd /home/tsw/research/outside/lab && ./run-step.sh $lab zz zz-stop.ts 200 100 | tr -d '\n' | cut -c1-90; echo)
D=$S/$root-stopped/eidnara/context/store.db
echo "--- stopped copy"
echo "raw, stopped: store.db=$(grep -a -o -E "$words" $D | wc -l)"
sqlite3 -readonly $D "select 'jobs rows with text', count(*) from memory_capture_jobs where text<>''; select 'jobs rows with the words', count(*) from memory_capture_jobs where text regexp '$words';" 2>/dev/null
for w in $(grep -a -o -E "$words" $D | sort -u); do echo "$w: jobs=$(sqlite3 -readonly $D "select count(*) from memory_capture_jobs where text like '%$w%';") tags=$(sqlite3 -readonly $D "select count(*) from tags where cast(source_bytes as text) like '%$w%';") raw=$(grep -a -o "$w" $D | wc -l)"; done
