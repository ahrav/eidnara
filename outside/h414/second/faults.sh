#!/bin/bash
# Outside seat h414: planted faults of the client, each run through `ThroughProgram` on the scripted provider, as the
# README's block runs it (plain) and with every variation of the answer lines, on both case directories.
#   faults.sh <records dir>              every fault of faults.list, eight at a time, and faults.tsv behind them
#   faults.sh <records dir> <fault>      one fault
# A fault is made of filter.ts by the sed commands of its line in faults.list, which name lines by number, so the
# script holds filter.ts to the digest it was written against. A run that has not ended in 300 s is ended and counts
# as one that shows the fault. H414_CELLS names a private directory for the named pipes.
set -u
PATH=/opt/node/line-24/bin:$PATH
here=$(cd "$(dirname "$0")" && pwd); checkout=$(cd "$here/../../.." && pwd)
records=$1; mkdir -p "$records"; records=$(cd "$records" && pwd)
of=cf4716d72b40f9da8dfad2ba0782561ff70567c39202310fdf5f99c3d9060804
[ "$(sha256sum < "$here/filter.ts" | cut -d ' ' -f 1)" = "$of" ] || { echo "filter.ts is not the file that faults.list names lines of" >&2; exit 2; }

one() {
  local fault=$1 commands work
  commands=$(grep -v '^#' "$here/faults.list" | awk -F'\t' -v fault="$fault" '$1 == fault {print $2}')
  [ -n "$commands" ] || { echo "no fault $fault" >&2; return 2; }
  work=$(mktemp -d "${H414_CELLS:?}/f.XXXXXX"); chmod 700 "$work"; mkdir -m 700 "$work/pipes"
  # The commands hold spaces of their own, so they are taken apart at a space that stands ahead of a line number.
  printf '%s\n' "$commands" | sed 's/ \([0-9][0-9]*s#\)/\n\1/g' > "$work/commands.sed"
  sed -f "$work/commands.sed" "$here/filter.ts" > "$work/filter.ts"
  local changed; changed=$(diff "$here/filter.ts" "$work/filter.ts" | grep -c '^>')
  local wanted; wanted=$(grep -c . "$work/commands.sed")
  diff "$here/filter.ts" "$work/filter.ts" > "$records/$fault.diff"
  local line="$fault"$'\t'"$changed of $wanted"
  for cell in "release scripted program" "release scripted program-varied" "version-2 scripted-write program" "version-2 scripted-write program-varied"; do
    set -- $cell
    local name=$fault.$1.$3 vary=
    [ "$3" = program-varied ] && vary=all
    env ${vary:+H414_VARY=$vary} H414_PIPES="$work/pipes" H414_HOST_REVISION="h414-fault-$fault" \
      timeout 300 "$checkout/target/debug/second" "$1" "$2" "$3" "$records/$name.json" bun run "$work/filter.ts" > "$records/$name.log" 2>&1
    local status=$?
    echo "exit $status" >> "$records/$name.log"
    if [ "$status" = 0 ] && [ -f "$records/$name.json" ]; then
      line+=$'\t'$(jq -r '[([.cases[] | select(.result == "pass")] | length), ([.cases[] | select(.result == "fail")] | length)] | "\(.[0]), \(.[1])"' "$records/$name.json")
    else
      line+=$'\t'"no report (exit $status)"
    fi
  done
  printf '%s\n' "$line" > "$records/$fault.line"
  rm -rf "$work"
}

if [ $# -ge 2 ]; then one "$2"; exit; fi
grep -v '^#' "$here/faults.list" | cut -f 1 | xargs -P 8 -I{} "$0" "$records" {}
{
  printf 'fault\tlines changed\trelease, plain: passed, failed\trelease, varied\tversion 2, plain\tversion 2, varied\n'
  cat "$records"/*.line
} > "$records/faults.tsv"
rm -f "$records"/*.line
echo done > "$records/faults.done"
