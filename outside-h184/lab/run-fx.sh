#!/bin/bash
# run-fx.sh NAME REPO FIXTURE [STEP...]: puts the stopped release-1 root back, starts a lab of the tree REPO named NAME
# with the fixture daemon FIXTURE on that root, runs the steps (default: the extractor's lines, the start, the queue,
# the blocks, the queue again, the stop with a copy to <S>/snap/NAME) and waits for the lab's end.
S=$(cat /home/tsw/h184-scratch-path)
L=/home/tsw/research/outside/lab
name=$1; repo=$2; fixture=$3; shift 3
[ $# -gt 0 ] || set -- t00-captures.ts 01-start.ts t03-jobs.ts t02-blocks.ts t03-jobs.ts zz-stop.ts
[ "${H184_NO_RESTORE:-}" = 1 ] || "$L/restore.sh"
rm -rf "$S/lab-$name" "$S/snap/$name"
"$L/mk.sh" "$name" "$repo" > /dev/null
H184_FIXTURE=$fixture H184_ROOT=r1 H184_TAG=$name H184_COPY_TO=snap/$name "$L/start-lab.sh" "$name" "$repo"
for i in $(seq 1 60); do [ -f "$S/lab-$name/out/_started.json" ] && break; sleep 0.5; done
"$L/chain.sh" "$name" "$@"
timeout 60 tail --pid="$(cat "$S/lab-$name/lab.pid")" -f /dev/null
grep -E '^==|"ok"' "$S/lab-$name/chain.log" | tr '\n' ' '; echo
