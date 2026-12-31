#!/bin/bash
# Outside seat h430: each published case file alone, on the scripted provider with `write`, through the client that
# answers a Find from a cache which no binding owns (client/relay-leaky.ts), with a cache of its own for each file.
here=$(cd "$(dirname "$0")" && pwd)
checkout=$(cd "$here/../.." && pwd)
S=${H430_SCRATCH:?name a scratch directory of your own in H430_SCRATCH}
F=$checkout/crates/portable-conformance
out=$here/runs/leaky-sweep.tsv
export PATH=/opt/node/line-24/bin:$PATH
printf 'set\tfile\tresult\tstep\treason\n' > "$out"
for d in fixtures fixtures-version-2; do
  for f in "$F/$d"/*.json; do
    b=$(basename "$f" .json)
    one=$(mktemp -d "$S/one.XXXX"); cp "$f" "$one/"
    n=$(mktemp -d "$S/d.XXXX"); mkdir -m 700 "$n/data"
    "$checkout/target/debug/second-host" scripted-write "$one" "$n/data" /usr/bin/bun run "$here/client/relay-leaky.ts" "$n/cache" > "$n/report.json" 2> "$n/err"
    if head -c 1 "$n/report.json" | grep -q '{'; then
      jq -r --arg d "$d" --arg b "$b" '.cases[0] | "\($d)\t\($b)\t\(.result)\t\(.step // "-")\t\((.reason // "")|.[0:160])"' "$n/report.json" >> "$out"
    else
      printf '%s\t%s\t%s\t-\t%s\n' "$d" "$b" "no report" "$(head -c 160 "$n/report.json" | tr '\n\t' '  ')" >> "$out"
    fi
    rm -rf "$one" "$n"
  done
done
