#!/bin/bash
# Seat h375: which merge of the default branch turned the repository's typed walk red in its two "ends early" cells.
# A binary search over the first-parent commits between GOOD (the merge that brought the walk, #2301) and BAD
# (59ad26f513, the merge of #2520, red in this seat's run), in the seat's one build tree. Each step builds what the
# walk's header names and runs `bun scripts/typed-walk.ts`. At the end the checkout is put back at the tip and built.
# bisect-walk.sh <pid to wait for first>
S=/data/tsw/tmp/h375.Hpt5ex
export PATH=/opt/node/line-24/bin:$PATH
TIP=225fe36e0c234eeeabdb048f38d3bf2aa530dd73
GOOD=9841738572
BAD=59ad26f513
LOG=$S/logs/bisect-walk.log
cd /data/tsw/checkout || exit 1
[ -n "$1" ] && tail --pid="$1" -f /dev/null
build() {
  cargo +1.98 build -p daemon --bin eidnara-host --locked &&
  { cargo +1.98 build --locked -p portable-conformance --example resumed_task 2>/dev/null || true; } &&
  bun install --frozen-lockfile &&
  bun run --cwd packages/shm-native build &&
  bun run --cwd packages/opencode-plugin build &&
  bun run --cwd packages/e2e-tests ensure:pi-dist
}
# verdict <commit>: prints good, bad or unknown
verdict() {
  local commit=$1 log=$S/logs/walk-at-$1.log
  { date -u +%T; git checkout -q --detach "$commit" && git rev-parse HEAD; } > "$log" 2>&1
  build > "$S/logs/walk-at-$commit.build.log" 2>&1; echo "build exit=$?" >> "$log"
  ( cd packages/e2e-tests && TMPDIR="$S/tw" timeout 900 bun scripts/typed-walk.ts ) >> "$log" 2>&1; echo "typed-walk exit=$?" >> "$log"
  date -u +%T >> "$log"
  if grep -q 'the first session ends early: expected' "$log"; then echo bad
  elif [ "$(grep -c 'the first session ends early: known limit' "$log")" = 2 ]; then echo good
  else echo unknown; fi
}
mapfile -t commits < <(git rev-list --first-parent --reverse "$GOOD..$BAD")
echo "$(date -u +%T) ${#commits[@]} commits behind $GOOD up to $BAD" > "$LOG"
v=$(verdict "$GOOD"); echo "$(date -u +%T) $GOOD (the walk's own merge) $v" >> "$LOG"
if [ "$v" = good ]; then
  lo=-1; hi=$((${#commits[@]} - 1))   # commits[hi] is BAD and is bad; index -1 is GOOD
  while [ $((hi - lo)) -gt 1 ]; do
    mid=$(((lo + hi) / 2)); c=${commits[$mid]}
    v=$(verdict "$c"); echo "$(date -u +%T) $(git log -1 --format='%h %s' "$c" | cut -c1-110) $v" >> "$LOG"
    case $v in good) lo=$mid ;; bad) hi=$mid ;; *) echo "stopped at an unknown verdict" >> "$LOG"; break ;; esac
  done
  echo "first bad: $(git log -1 --format='%h %cI %s' "${commits[$hi]}")" >> "$LOG"
fi
git checkout -q --detach "$TIP"
build > "$S/logs/walk-at-tip-again.build.log" 2>&1; echo "$(date -u +%T) back at the tip, build exit=$?" >> "$LOG"
cargo +1.98 build -p portable-conformance --example reference_client --example resumed_task >> "$S/logs/walk-at-tip-again.build.log" 2>&1
echo "$(date -u +%T) done" >> "$LOG"
