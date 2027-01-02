#!/usr/bin/env bash
# unreadable.sh <room>: the user's file is one that the daemon cannot read whole, on the pinned build of release 1
# and, with H620_BUILD=2, on a build of the tip. The contract page at the tip says of such a file: "the last whole
# version of that file that the daemon holds stands in its place. Where the daemon holds none, as after its start
# [...], the binding reaches none of the project's memory until it ends, also where the file never turned memory
# off". Both daemons run already, and no-boolean.sh has seeded the memory of `ws-n` on each.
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
# A daemon that has just started holds no version of the file.
fresh() { chmod -f 700 "$file"; rm -rf "${file:?}"; under "$bin" restart < /dev/null > /dev/null; sleep 2; }
put() {
  case "$1" in
    "empty") : > "$file" ;;
    "cut short") printf '{ "memory": { "enabled": tr' > "$file" ;;
    "malformed") printf '{ "memory": { "enabled": true } } }\n' > "$file" ;;
    "a JSON value that is no object") printf '[1, 2]\n' > "$file" ;;
    "no UTF-8 text") printf '{ "colour": "\377\376" }\n' > "$file" ;;
    "over 1 MiB") { printf '{ "colour": "'; head -c 1100000 /dev/zero | tr '\0' 'a'; printf '" }\n'; } > "$file" ;;
    "no regular file") mkdir "$file" ;;
    "reading refused") printf '{ "memory": { "enabled": true } }\n' > "$file"; chmod 000 "$file" ;;
  esac
}
echo "## the daemon holds no version of the user's file"
for kind in "empty" "cut short" "malformed" "a JSON value that is no object" "no UTF-8 text" "over 1 MiB" "no regular file" "reading refused"; do
  fresh; before=$(found); put "$kind"; echo "$kind: with no file, $before; with it, $(found)"
done
fresh
echo "## the daemon holds a whole version of the user's file"
printf '{ "memory": { "enabled": false } }\n' > "$file"; echo "a whole file that turns memory off: $(found)"
printf '{ "memory": { "enabled": fal' > "$file"; echo "the same file cut short behind it: $(found)"
printf '{ "memory": { "enabled": true } }\n' > "$file"; echo "a whole file that leaves memory on: $(found)"
printf '{ "memory": { "enabled": tr' > "$file"; echo "the same file cut short behind it: $(found)"
fresh; echo "no file again: $(found)"
