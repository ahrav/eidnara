#!/usr/bin/env bash
# other-letters.sh <room>: the memory switch in other spellings, and a workspace id in other bytes, on the pinned
# build of release 1 and on a build of the tip. The contract page at the tip says that a build made from a revision
# that holds the sentence takes `enabled` at the top level, `memory.enabled` as one key and `enabled` inside `memory`,
# "compared without letter case, and `enabled` with or without its last letter", that a `true` under them sets
# nothing, and that "the pinned build of release 1 follows the setting itself alone, `enabled` inside `memory` in
# exactly these letters". It says that `workspace` is "compared byte for byte as decoded values, without
# normalization, trimming or folding letter case". Both daemons run already, and no-boolean.sh has seeded `ws-n`.
set -u
room=${1:?room}
bin() { if [ "$1" = 1 ]; then echo "$room/c1/build/payload/bin/eidnara-host"; else echo /data/tsw/checkout/packages/host-linux-x64-gnu/payload/bin/eidnara-host; fi; }
name() { if [ "$1" = 1 ]; then echo "release 1"; else echo "the tip"; fi; }
under() { c=$1; shift; env -i PATH=/usr/bin:/bin HOME="$c/home" XDG_CONFIG_HOME="$c/config" XDG_DATA_HOME="$c/data" "$@"; }
found() {
  out=$(under "$room/c$1" "$room/c1/build/reference_client" "$2" "$3" "$(bin "$1")" gateway 2>&1); code=$?
  if echo "$out" | grep -q '"results":\[{'; then echo "finds the memory"
  elif echo "$out" | grep -q 'named no result'; then echo "no result, the source reports $(echo "$out" | grep -o '"outcome":"[a-z]*","freshness":"[a-z]*"' | head -1 | cut -d'"' -f4)"
  else echo "$(echo "$out" | grep -v '"event"' | tail -1 | cut -c1-120) (exit $code)"; fi
}
file() { echo "$room/c$1/config/eidnara/eidnara.jsonc"; }
echo "## the switch in other spellings: release 1 | the tip"
for who in 1 2; do rm -f "$(file $who)"; done
echo "no file: $(found 1 ws-n ferry) | $(found 2 ws-n ferry)"
for text in '{ "Memory": { "enabled": false } }' '{ "memory": { "Enabled": false } }' '{ "memory": { "enable": false } }' \
  '{ "enable": false }' '{ "MEMORY.ENABLE": false }' '{ "Memory": "off" }' '{ "Memory": true }' \
  '{ "memory": { "enabled": true }, "enabled": false }' '{ "memory": { "enabled": true }, "memory.enabled": "no" }' \
  '{ "memory": { "enabled": false }, "enabled": true }' '{ "memory": { "enabled": true }, "enabled": true, "memory.enabled": true }'; do
  for who in 1 2; do printf '%s\n' "$text" > "$(file $who)"; done
  echo "$text: $(found 1 ws-n ferry) | $(found 2 ws-n ferry)"
  for who in 1 2; do rm -f "$(file $who)"; done
done
echo "no file again: $(found 1 ws-n ferry) | $(found 2 ws-n ferry)"
echo "## the workspace id in other bytes: release 1 | the tip"
composed=$(printf 'caf\303\251'); apart=$(printf 'cafe\314\201')
for who in 1 2; do
  under "$room/c$who" "$(bin $who)" gateway --seed "{\"workspace\":\"$composed\",\"existing_project\":false,\"write\":{\"put\":{\"name\":\"bytes-$(date -u +%H%M%S)\",\"memory\":{\"category\":\"FACT\",\"summary\":\"the kiln is fired on fridays\",\"rationale\":\"\",\"source_kind\":\"assistant\",\"lineage\":\"eidnara_memory\"}}}}" > /dev/null 2>&1
done
echo "ws-n: $(found 1 ws-n ferry) | $(found 2 ws-n ferry)"
echo "WS-N: $(found 1 WS-N ferry) | $(found 2 WS-N ferry)"
echo "ws-n with a space behind it: $(found 1 'ws-n ' ferry) | $(found 2 'ws-n ' ferry)"
echo "the seeded id with one composed letter (c3 a9): $(found 1 "$composed" kiln) | $(found 2 "$composed" kiln)"
echo "the same word with the letter and its accent apart (65 cc 81): $(found 1 "$apart" kiln) | $(found 2 "$apart" kiln)"
