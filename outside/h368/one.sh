#!/bin/sh
# Outside seat h368: one run of one case directory on one provider, in the environment and under the wrappers that
# the caller set up (a variation is the caller's: a working directory, a umask, a limit, a CPU set, an environment).
# Usage: one.sh <out dir> <label> <provider> <set>
#   provider: scripted | scripted-both | scripted-write | pinned | real
#   set:      v1 (crates/portable-conformance/fixtures) | v2 (fixtures-version-2) | a directory of case files
# H368_BINS names the directory that holds the two test programs as `conformance` and `daemon` (links to the files
# that `cargo test --no-run` names); H368_DATA_PARENT the directory in which a pinned run makes its data root
# (the out dir by default). Prints the run's one line, or the words of the run that printed none.
set -u
out=$1 label=$2 provider=$3 set=$4
checkout=$(cd "$(dirname "$0")/../.." && pwd)
case $set in
  v1) cases=$checkout/crates/portable-conformance/fixtures ;;
  v2) cases=$checkout/crates/portable-conformance/fixtures-version-2 ;;
  *) cases=$set ;;
esac
bins=${H368_BINS:?names the directory of the two test programs}
parent=${H368_DATA_PARENT:-$out}
H368_OUT=$out/$label
H368_CASES=$cases
H368_PROVIDER=$provider
H368_DATA=$parent/dr-$label
export H368_OUT H368_CASES H368_PROVIDER H368_DATA
rm -f "$out/$label.line"
if [ "$provider" = real ]; then
  "$bins/daemon" outside_h368::h368_run_on_a_real_build --exact --nocapture >"$out/$label.log" 2>&1
else
  "$bins/conformance" h368_run --exact --nocapture >"$out/$label.log" 2>&1
fi
status=$?
if [ -s "$out/$label.line" ]; then
  printf '%s\t%s\t%s\n' "$label" "$status" "$(cat "$out/$label.line")"
else
  printf '%s\t%s\th368 no-line: %s\n' "$label" "$status" "$(grep -m1 -e panicked -e 'error' -A2 "$out/$label.log" | tr '\n' ' ' | cut -c1-400)"
fi
