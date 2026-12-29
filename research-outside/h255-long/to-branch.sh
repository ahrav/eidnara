#!/bin/bash
# to-branch.sh: the rig and the packed records into the worktree, under research-outside/h255-long/ (seat h255).
S=/data/tsw/tmp/h255.7hgr0P
O=/home/tsw/research/outside/out
D=$S/wt/research-outside/h255-long
mkdir -p "$D/runs" "$D/tables" "$D/traces"
cp /home/tsw/research/outside/rig/*.ts /home/tsw/research/outside/rig/*.sh /home/tsw/research/outside/rig/*.pl /home/tsw/research/outside/rig/README.md "$D/"
cp "$O"/table-pi.md "$O"/table-oc.md "$O"/table-[bcd]-pi.md "$O"/table-[bcd]-oc.md "$D/tables/" 2>/dev/null
for f in reopen-on.log reopen-count.log reopen-capture-calls.log; do [ -f "$O/$f" ] && cp "$O/$f" "$D/traces/$f"; done
[ -f "$S/reopen-off.log" ] && cp "$S/reopen-off.log" "$D/traces/reopen-off.log"
for f in inject-ab.marks inject-ab-a-pi-on-a-pass-lines.txt inject-ab-u1-pass-lines.txt; do [ -f "$O/$f" ] && cp "$O/$f" "$D/traces/$f"; done
mkdir -p "$D/tests" && cp "$O"/tests/*.txt "$D/tests/" 2>/dev/null
for f in strace-105-turns.txt strace-2010-turns.txt; do [ -f "$O/$f" ] && gzip -c "$O/$f" > "$D/traces/$f.gz"; done
for arm in /home/tsw/research/outside/runs/*/; do
  name=$(basename "$arm")
  mkdir -p "$D/runs/$name"
  for f in driver.log done.jsonl notices.jsonl opens.jsonl pi-events.jsonl oc-events.jsonl calls.jsonl.gz requests.jsonl.gz snaps.jsonl.gz last-request-2002.json.gz; do
    [ -f "$arm/$f" ] && cp "$arm/$f" "$D/runs/$name/$f"
  done
  [ -f "$arm/turns.jsonl" ] && gzip -nc "$arm/turns.jsonl" > "$D/runs/$name/turns.jsonl.gz"
done
du -sh "$D" | cut -f1
