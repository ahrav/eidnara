#!/bin/bash
# real-run.sh NAME BUILD LINGER_S: puts the stopped root back (H184_BASE), starts BUILD's eidnara-host on it under
# strace, lets it run LINGER_S seconds, stops it, copies the root to <S>/snap/NAME and writes the trace's table and the
# snapshot's difference from the base to the evidence directory.
S=$(cat /home/tsw/h184-scratch-path)
L=/home/tsw/research/outside/lab
E=/home/tsw/research/outside/evidence
name=$1; build=$2; linger=${3:-40}
base=${H184_BASE:-base2}
"$L/restore.sh"
H184_BUILD=$build "$L/traced-start.sh" "$S/r1/d" "$S/$name.trace" "$linger" > "$E/$name.run.txt" 2>&1
rm -rf "$S/snap/$name"; cp -a "$S/r1/d" "$S/snap/$name"
(cd "$L" && bun trace-tables.ts "$S/$name.trace" "$S/r1/d" "$S/snap/$base" "$S/snap/$name" > "$E/$name.trace-tables.txt" 2>&1)
"$L/snapdiff.sh" "$name" "$base" 2000 > "$E/$name.snapdiff.txt" 2>&1
head -3 "$E/$name.run.txt" | cut -c1-200
echo "artifact lines in the diff: $(grep -c 'artifacts/objects' "$E/$name.snapdiff.txt")"
grep -v 'artifacts/objects' "$E/$name.snapdiff.txt" | cut -c1-150 | head -60
