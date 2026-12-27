#!/bin/bash
# The daemon's start to its first answer, and the store's bytes on disk while it is stopped.
# Usage: startup.sh <label> <out.jsonl> [runs]
. ${H156_ENV:-/home/tsw/research/outside/env.sh}
label=$1; out=$2; runs=${3:-10}
cd "$S/proj" || exit 1
eidnara daemon stop --json > /dev/null 2>&1
ctx=$XDG_DATA_HOME/eidnara/context
bytes() { stat -c %s "$1" 2>/dev/null || echo 0; }
echo "{\"label\":\"$label\",\"what\":\"bytes_on_disk\",\"context_dir\":$(du -sb "$ctx" | cut -f1),\"store_db\":$(bytes "$ctx/store.db"),\"store_db_wal\":$(bytes "$ctx/store.db-wal"),\"kernel_sqlite\":$(bytes "$ctx/kernel/kernel.sqlite"),\"kernel_sqlite_wal\":$(bytes "$ctx/kernel/kernel.sqlite-wal"),\"kernel_dir\":$(du -sb "$ctx/kernel" | cut -f1),\"daemon_log\":$(bytes "$XDG_DATA_HOME/.eidnara-coordination/eidnara.log")}" | tee -a "$out"
for run in $(seq 1 "$runs"); do
  harness=pi; [ $((run % 2)) -eq 0 ] && harness=opencode
  t0=$(date +%s%N)
  eidnara daemon start --json > "$S/start.json" 2>&1
  t1=$(date +%s%N)
  first=$(cd /data/tsw/checkout/packages/e2e-tests && bun /home/tsw/research/outside/h156/first.ts $harness $((t0 / 1000000)))
  t2=$(date +%s%N)
  echo "{\"label\":\"$label\",\"what\":\"daemon_start\",\"run\":$run,\"start_command_ms\":$(( (t1 - t0) / 1000000 )),\"start_to_first_pass_answer_ms\":$(( (t2 - t0) / 1000000 )),\"first\":$first}" | tee -a "$out"
  [ "$run" -lt "$runs" ] && eidnara daemon stop --json > /dev/null 2>&1
done
