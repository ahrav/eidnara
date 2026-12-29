#!/bin/bash
# to-branch.sh: the rig and the packed records into the worktree, under research-outside/h255-long/ (seat h255).
S=/data/tsw/tmp/h255.7hgr0P
D=$S/wt/research-outside/h255-long
mkdir -p "$D/runs" "$D/tables"
cp /home/tsw/research/outside/rig/*.ts /home/tsw/research/outside/rig/*.sh /home/tsw/research/outside/rig/README.md "$D/"
cp /home/tsw/research/outside/out/table-pi.md /home/tsw/research/outside/out/table-oc.md "$D/tables/" 2>/dev/null
for arm in /home/tsw/research/outside/runs/*/; do
  name=$(basename "$arm")
  mkdir -p "$D/runs/$name"
  for f in driver.log done.jsonl notices.jsonl opens.jsonl pi-events.jsonl oc-events.jsonl calls.jsonl.gz requests.jsonl.gz snaps.jsonl.gz last-request-2002.json.gz; do
    [ -f "$arm/$f" ] && cp "$arm/$f" "$D/runs/$name/$f"
  done
  [ -f "$arm/turns.jsonl" ] && gzip -c "$arm/turns.jsonl" > "$D/runs/$name/turns.jsonl.gz"
done
du -sh "$D" | cut -f1
