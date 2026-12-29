#!/bin/bash
# archive.sh R DEST: the records of each finished arm under R, packed, into DEST/<arm>/ (seat h255).
R=$1; DEST=$2
for dir in "$R"/[abcd]-*-o*; do
  [ -d "$dir/out" ] || continue
  arm=$(basename "$dir")
  grep -q 'driver done' "$R/$arm.log" 2>/dev/null || continue
  [ -f "$DEST/$arm/driver.log" ] && continue
  mkdir -p "$DEST/$arm"
  for f in driver.log done.jsonl notices.jsonl opens.jsonl turns.jsonl pi-events.jsonl oc-events.jsonl status.json; do
    [ -f "$dir/out/$f" ] && cp "$dir/out/$f" "$DEST/$arm/$f"
  done
  for f in calls.jsonl requests.jsonl snaps.jsonl eidnara.log last-request-2000.json last-request-2002.json; do
    [ -f "$dir/out/$f" ] && gzip -c "$dir/out/$f" > "$DEST/$arm/$f.gz"
  done
  echo "$arm: $(du -sh "$DEST/$arm" | cut -f1)"
done
