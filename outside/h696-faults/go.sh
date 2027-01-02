#!/bin/bash
# usage: go.sh <case>...   runs each case in the background, its output in $S/out/<case>.out
S=/data/tsw/tmp/h696.kTlHJC
export PATH=/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin
cd "$S/h" || exit 9
cat cases.ts cases-clock.ts run-tail.ts > all-cases.ts 2>/dev/null || cat cases.ts run-tail.ts > all-cases.ts
for name in "$@"; do
  (timeout 3600 bun all-cases.ts "$name" > "$S/out/$name.out" 2>&1; echo "exit=$?" >> "$S/out/$name.out") &
  echo "$name pid $!"
done
wait
