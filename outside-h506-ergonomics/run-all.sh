#!/bin/bash
# Runs every mode of the stand-in at once, waits for all, and prints one block a mode. Usage: run-all.sh <client> <out dir>.
client=$1; out=$2
here=$(cd "$(dirname "$0")" && pwd)
modes="ok exit-3 bind-unoffered bind-other-id bind-no-line bind-not-json bind-unsupported bind-unreachable find-other-id find-two-results find-other-source find-not-json find-late find-unavailable find-denied find-no-match find-partial find-stale find-exit read-no-scope read-other-id read-other-revision read-late read-missing read-unavailable read-denied"
mkdir -p "$out"
for mode in $modes; do "$here/run-one.sh" "$client" "$mode" "$out" & done
wait
for mode in $modes; do
  printf '=== mode %s: exit status %s after %s s\n' "$mode" "$(cat "$out/$mode.status")" "$(cat "$out/$mode.seconds")"
  printf -- '--- standard output (%s bytes)\n' "$(wc -c < "$out/$mode.stdout")"; cat "$out/$mode.stdout"
  printf -- '--- standard error (%s bytes)\n' "$(wc -c < "$out/$mode.stderr")"; cat "$out/$mode.stderr"
done
