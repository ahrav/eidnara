#!/bin/bash
# Runs each planted host against the scripted gateway, checks the recorded wire, and holds the checker's row for the
# planted rule to the count worked by hand: `broken/instances`. It needs no daemon and no build of the product.
# usage: selftest.sh <path of wiretap> <scratch dir, which it fills with traces>
wiretap=$1; scratch=$2
here=$(cd "$(dirname "$0")" && pwd)
gateway=$here/gateways/always-changed.sh
failed=0
# row <label> <rule> <expected> <fault>...: each fault is one gateway process, in order, in one directory of traces.
row() {
  label=$1; rule=$2; expected=$3; shift 3
  traces=$scratch/$label; [ -n "${row_kept:-}" ] || rm -rf "$traces"; mkdir -p "$traces"
  for fault in "$@"; do
    "$here/planted/host.sh" "$fault" "$wiretap" record "$traces" -- "$gateway" > "$traces/$fault.out" 2>&1 < /dev/null
  done
  got=$("$wiretap" check --label "$label" "$traces" | awk -F'\t' -v rule="$rule" 'index($2, rule) == 1 { sub(/instances /, "", $3); sub(/broken /, "", $4); print $4 "/" $3 }')
  all=$("$wiretap" check --label "$label" "$traces" | awk -F'\t' '$2 ~ /^[RA][0-9] / { sub(/broken /, "", $4); sum += $4 } END { print sum }')
  if [ "$got" = "$expected" ]; then word=ok; else word=FAILED; failed=1; fi
  printf '%-16s %-34s expected %-5s got %-5s broken lines of every rule: %s  %s\n' "$label" "$rule" "$expected" "$got" "$all" "$word"
}
row keeps "R6" 0/4 keeps
[ "$all" = 0 ] || { echo "keeps: the control broke a rule"; failed=1; }
row refused-line "R1" 1/2 refused-line
row reuse-id "R2" 1/3 reuse-id
row id-from-handle "R3" 1/2 id-from-handle
row ungated-write "R4" 1/1 ungated-write
UNOFFERED_VERSION=7 row goes-on "R5" 1/1 goes-on
row follow-six "R6" 3/7 follow-six
row same-write-id "R7" 1/1 same-write-id
# Two gateway processes in one directory: the second host sends the handle that the first one was given.
traces=$scratch/old-handle; rm -rf "$traces"; mkdir -p "$traces"
"$here/planted/host.sh" keeps "$wiretap" record "$traces" -- "$gateway" > "$traces/keeps.out" 2>&1 < /dev/null
export PLANTED_HANDLE=$(sed -n 's/.*"handle":"\([^"]*\)".*/\1/p' "$traces/keeps.out" | head -1)
row_kept=1 row old-handle "R8" 1/1 old-handle
row find-first "A1" 1/1 find-first
READ_ANSWER=denied row resend-denied "A2" 1/2 resend-denied
row resend-early "A3" 1/1 resend-early
row second-reach "A4" 1/2 second-reach
SERVED_VERSIONS="1 2" row other-versions "A5" 1/2 other-versions
exit $failed
