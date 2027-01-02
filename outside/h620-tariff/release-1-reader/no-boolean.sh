#!/usr/bin/env bash
# no-boolean.sh <room>: the user's file holds a `memory.enabled` that is no boolean, or a `memory` that is no object,
# on the pinned build of release 1 and, with H620_BUILD=2, on a build of the tip. The contract page at the tip says
# of each that it counts as `memory.enabled` set to `false`, "here and wherever this document names the setting".
# The daemon of <room>/c1, unpacked and started by the README's block, runs already; so does the tip's under <room>/c2.
set -u
room=${1:?room}
# H620_BUILD=2 takes the build of the tip, whose daemon runs under <room>/c2; release 1's reference client asks both.
who=${H620_BUILD:-1}
c="$room/c$who"
if [ "$who" = 1 ]; then bin="$room/c1/build/payload/bin/eidnara-host"; else bin=/data/tsw/checkout/packages/host-linux-x64-gnu/payload/bin/eidnara-host; fi
under() { env -i PATH=/usr/bin:/bin HOME="$c/home" XDG_CONFIG_HOME="$c/config" XDG_DATA_HOME="$c/data" "$@"; }
found() {
  out=$(under "$room/c1/build/reference_client" ws-n ferry "$bin" gateway 2>&1); code=$?
  if echo "$out" | grep -q '"results":\[{'; then echo "finds the memory (exit $code)"
  elif echo "$out" | grep -q 'named no result'; then echo "the Find named no result (exit $code); the source reports $(echo "$out" | grep -o '"outcome":"[a-z]*","freshness":"[a-z]*"' | head -1)"
  else echo "$(echo "$out" | grep -v '"event"' | tail -1 | cut -c1-160) (exit $code)"; fi
}
echo "the build: $(under "$bin" --version | tr '\n' ' ')"
touch "$c/data/eidnara/portable-seeding.marker"
echo "seeded: $(under "$bin" gateway --seed "{\"workspace\":\"ws-n\",\"existing_project\":false,\"write\":{\"put\":{\"name\":\"no-boolean-$(date -u +%H%M%S)\",\"memory\":{\"category\":\"FACT\",\"summary\":\"the ferry leaves at seven\",\"rationale\":\"\",\"source_kind\":\"assistant\",\"lineage\":\"eidnara_memory\"}}}}" 2>&1 | tail -1)"
under "$bin" restart < /dev/null > /dev/null; sleep 2
file="$c/config/eidnara/eidnara.jsonc"; mkdir -p "$c/config/eidnara"; rm -f "$file"
echo "no file: $(found)"
for text in '{ "memory": { "enabled": false } }' '{ "memory": { "enabled": true } }' '{ "memory": { "enabled": "false" } }' \
  '{ "memory": { "enabled": 0 } }' '{ "memory": { "enabled": null } }' '{ "memory": null }' '{ "memory": "off" }' \
  '{ "memory": [] }' '{ "memory": false }'; do
  printf '%s\n' "$text" > "$file"; echo "$text: $(found)"; rm -f "$file"
done
echo "no file again: $(found)"
