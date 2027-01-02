#!/bin/bash
# The mock recall from nothing, in a room of its own: four daemons, twelve rules a set, the count at three moments.
# usage: H675_ROOM=<a new directory, short> mock-recall.sh <checkout with target/release/eidnara-host built>
# Bun 1.3.14 and a Node.js of line 24 stand first on the PATH. The room's path plus "/a/data" stays under 84 bytes.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
R=${H675_ROOM:?name a room}
checkout=${1:?name the checkout}
mkdir -p "$R/mock" "$R/records" "$R/instrument" "$R/export" "$R/host"
ln -sfn "$here" "$R/tools"
digest=$(bun "$here/make-payload.ts" "$checkout" "$checkout/target/release/eidnara-host" "$R/build")
host() { "$here/host.sh" "$@" < /dev/null; }
for n in a b c d; do
  mkdir -p -m 700 "$R/$n/data" "$R/$n/config" "$R/$n/home" "$R/$n/tmp"
  host "$n" start --payload-dir "$R/build" --payload-manifest-digest "$digest" > /dev/null
done
export TMPDIR="$R/a/tmp"
for triple in mock:a:b numbered:c:d; do
  IFS=: read -r set source receiver <<< "$triple"
  bun "$here/mock-setup.ts" give "$set" > "$R/mock/give-$set.out"
  host "$source" workspace archive --workspace "ws-$set" --operator mock-recall > /dev/null 2>&1
  host "$source" workspace export --workspace "ws-$set" --operator mock-recall --to "$R/export/ws-$set.jsonl" > "$R/mock/export-$set.out" 2>&1
  host "$source" workspace restore --workspace "ws-$set" --operator mock-recall > /dev/null 2>&1
  host "$receiver" workspace import --workspace "ws-$set" --operator mock-recall --from "$R/export/ws-$set.jsonl" --principal ana=ana > "$R/mock/import-$set.out" 2>&1
  host "$receiver" workspace import --workspace "ws-${set}2" --operator mock-recall --from "$R/export/ws-$set.jsonl" --principal ana=ana >> "$R/mock/import-$set.out" 2>&1
  bun "$here/baseline.ts" "$set" 1-given > /dev/null
  bun "$here/mock-score.ts" "$set" 1-given > /dev/null
  bun "$here/mock-setup.ts" correct "$set" > "$R/mock/correct-$set.out"
  bun "$here/baseline.ts" "$set" 2-corrected > /dev/null
  bun "$here/mock-score.ts" "$set" 2-corrected > /dev/null
  : > "$R/mock/erase-$set.out"
  for key in $(bun -e "console.log(JSON.parse(require('fs').readFileSync('$R/mock/manifest-$set.json','utf8')).rules.map((rule) => rule.key).join(' '))"); do
    host "$source" workspace erase-record --workspace "ws-$set" --key "$key" --operator mock-recall --principal ana >> "$R/mock/erase-$set.out" 2>&1 || echo "exit $?" >> "$R/mock/erase-$set.out"
  done
  bun "$here/baseline.ts" "$set" 3-erased > /dev/null
  bun "$here/mock-score.ts" "$set" 3-erased 2-corrected > /dev/null
  echo "set $set: $(grep -c '"state":"done"' "$R/mock/erase-$set.out") erases answered done"
done
for n in a b c d; do host "$n" stop > /dev/null 2>&1 || true; done
head -1 "$R"/mock/score-*.txt
