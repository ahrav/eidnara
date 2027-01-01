#!/usr/bin/env bash
# seat h515: roadb.sh <name> <workspace>: the documents' road for a renamed project on the build of fa8c42963b (data root k2669b), each act timed:
# the folder renamed, an empty folder at the old path, archive, export, import at the new path, delete-memory at the old path, restore there.
export ROOT=k2669b BUILD=t2669
. /data/tsw/tmp/h515.PBlvGe/env.sh
name=$1; ws=$2; OLD="$S/pr/$name"; NEW="$S/pr/$name-renamed"; F="$S/$name-2669.export"
timed() { local t0 t1 rc; echo "\$ $*" | sed "s|$S|\$S|g" | tee -a $W; t0=$(date +%s%N); "$@" > "$S/roadb.out" 2>&1; rc=$?; t1=$(date +%s%N); sed "s|$S|\$S|g" "$S/roadb.out" | cut -c1-400 | tee -a $W; echo "  (exit $rc, $(( (t1 - t0) / 1000000 )) ms)" | tee -a $W; }
note "R-B $name: the folder renamed (mv), an empty folder at the old path, then the road's acts, each timed"
mv "$OLD" "$NEW"; mkdir -p "$OLD"
timed host workspace archive --workspace "$ws" --directory "$OLD" --operator op1
timed host workspace export --workspace "$ws" --directory "$OLD" --operator op1 --to "$F"
[ -f "$F" ] && echo "  the file: $(wc -l < "$F") lines, $(wc -c < "$F") bytes" | tee -a $W
timed host workspace import --workspace "$ws" --directory "$NEW" --operator op1 --from "$F"
timed host workspace show --workspace "$ws" --directory "$NEW"
timed host workspace delete-memory --workspace "$ws" --directory "$OLD" --operator op1
timed host workspace restore --workspace "$ws" --directory "$OLD" --operator op1
timed host workspace show --workspace "$ws" --directory "$OLD"
timed host workspace show --workspace "$ws" --directory "$NEW"
