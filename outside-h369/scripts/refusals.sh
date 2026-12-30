#!/bin/bash
# The walk's words where one prerequisite of its header is missing. Each case ends before a cell starts.
S=$1
export XDG_CACHE_HOME=$S/cache
cd /data/tsw/checkout/packages/e2e-tests
out=$S/runs/refusals; mkdir -p $out $S/shim-node $S/shim-opencode $S/w
BASE=/opt/node/line-24/bin:$PATH
case_run() { # name, then the command
  local name=$1; shift
  local t0=$(date +%s.%N)
  "$@" > "$out/$name.stdout" 2> "$out/$name.stderr"
  local rc=$?
  local t1=$(date +%s.%N)
  printf '%s: status %s, %.1f s\n' "$name" "$rc" "$(echo "$t1 - $t0" | bc)" >> "$out/summary.txt"
}
: > "$out/summary.txt"
# 1. no TMPDIR
case_run no-tmpdir env -u TMPDIR PATH=$BASE bun scripts/typed-walk.ts
# 2. a TMPDIR whose real path has 42 bytes
long=$S/w/$(printf 'd%.0s' $(seq 1 $((42 - ${#S} - 3))))
mkdir -p "$long"; chmod 700 "$long"
echo "long TMPDIR: $long (${#long} bytes)" >> "$out/summary.txt"
case_run tmpdir-42-bytes env TMPDIR=$long PATH=$BASE bun scripts/typed-walk.ts
# 3. a node first on the path that is not the pinned file (a script that starts the pinned one)
printf '#!/bin/sh\nexec /opt/node/line-24/bin/node "$@"\n' > $S/shim-node/node; chmod 755 $S/shim-node/node
case_run node-not-pinned env TMPDIR=$S/w PATH=$S/shim-node:$BASE bun scripts/typed-walk.ts
# 4. an opencode first on the path that is not the pinned file
printf '#!/bin/sh\nexec /home/tsw/.local/bin/opencode "$@"\n' > $S/shim-opencode/opencode; chmod 755 $S/shim-opencode/opencode
case_run opencode-not-pinned env TMPDIR=$S/w PATH=$S/shim-opencode:$BASE bun scripts/typed-walk.ts
# 5. the example not built
mv /data/tsw/checkout/target/debug/examples/resumed_task $S/resumed_task.kept
case_run task-not-built env TMPDIR=$S/w PATH=$BASE bun scripts/typed-walk.ts
mv $S/resumed_task.kept /data/tsw/checkout/target/debug/examples/resumed_task
# 6. the host binary not built
mv /data/tsw/checkout/target/debug/eidnara-host $S/eidnara-host.kept
case_run host-not-built env TMPDIR=$S/w PATH=$BASE bun scripts/typed-walk.ts
mv $S/eidnara-host.kept /data/tsw/checkout/target/debug/eidnara-host
echo done >> "$out/summary.txt"
