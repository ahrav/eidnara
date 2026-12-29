#!/usr/bin/env bash
# Seat h247: bisects one message over the first-parent line. Usage: bisect.sh <scratch> <clone-name> <good> <bad> <pi|oc> <class> <token>
# <scratch>/<clone-name> is a clone of the repository; <scratch>/harness holds this directory.
set -u
scratch="$1"; name="$2"; good="$3"; bad="$4"; harness="$5"; klass="$6"; token="$7"
out="$scratch/out/bisect-$name"; mkdir -p "$out"
cd "$scratch/$name" || exit 2
git bisect reset > /dev/null 2>&1
git bisect start --first-parent "$bad" "$good" > "$out/bisect.log" 2>&1
git bisect run "$scratch/harness/bisect-step.sh" "$scratch" "$scratch/harness" "$harness" "$klass" "$token" "$out" >> "$out/bisect.log" 2>&1
git bisect log > "$out/bisect-decisions.log" 2>&1
echo BISECT-DONE >> "$out/bisect.log"
