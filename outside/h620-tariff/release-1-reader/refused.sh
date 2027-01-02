#!/usr/bin/env bash
# refused.sh <room> [setting]: the user's file is whole and holds a value of the wrong type for another setting, on
# the pinned build of release 1 and, with H620_BUILD=2, on a build of the tip. The contract page at the tip says:
# "Where the daemon reads a file whole and refuses it for another of its settings, the last version that it accepted
# and still holds stands in its place, and a `false` in either version turns memory off; where it holds none, a
# `false` in the refused file does." Both daemons run already, and no-boolean.sh has seeded `ws-n` on each.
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
file="$c/config/eidnara/eidnara.jsonc"; mkdir -p "$c/config/eidnara"
log="$c/data/.eidnara-coordination/eidnara.log"
fresh() { rm -f "$file"; under "$bin" restart < /dev/null > /dev/null; sleep 2; }
# What the daemon's log gained since the mark, cut to the lines that name the configuration.
mark() { lines=$(wc -l < "$log" 2>/dev/null || echo 0); }
said() { tail -n +"$((lines + 1))" "$log" 2>/dev/null | grep -a -i 'config\|eidnara.jsonc' | sed "s|$room|<room>|g" | cut -c1-260 | sort -u | head -3; }
other=${2:-'"toast_duration_ms": "long"'}
echo "## the other setting: $other"
fresh; mark
printf '{ "memory": { "enabled": true }, %s }\n' "$other" > "$file"; echo "the daemon holds no version; memory on beside the other setting: $(found)"; said
fresh
printf '{ "memory": { "enabled": false }, %s }\n' "$other" > "$file"; echo "the daemon holds no version; memory off beside the other setting: $(found)"
fresh
printf '{ "memory": { "enabled": false } }\n' > "$file"; echo "an accepted file that turns memory off: $(found)"
printf '{ "memory": { "enabled": true }, %s }\n' "$other" > "$file"; echo "behind it, memory on beside the other setting: $(found)"
fresh
printf '{ "memory": { "enabled": true } }\n' > "$file"; echo "an accepted file that leaves memory on: $(found)"
printf '{ "memory": { "enabled": false }, %s }\n' "$other" > "$file"; echo "behind it, memory off beside the other setting: $(found)"
printf '{ "memory": { "enabled": true }, %s }\n' "$other" > "$file"; echo "behind it, memory on beside the other setting: $(found)"
fresh; echo "no file again: $(found)"
