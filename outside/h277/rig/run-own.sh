#!/bin/bash
# Seat h277: the cells of a memory kept for one person. The user's file names the person for these cells alone.
S=/data/tsw/tmp/h277.Cm7obu
cd $S/rig || exit 9
file=$S/h/.config/eidnara/eidnara.jsonc
cp $file $S/out/eidnara.jsonc.before-own
sed -i 's#^{#{\n  "principal": "alice",#' $file
cat $file
export H277_PRINCIPAL=alice
for cell in "$@"; do
  echo "$(date -u +%T) START $cell"
  timeout 900 /usr/bin/bun race.ts "$cell" 14
  echo "$(date -u +%T) END $cell (exit $?)"
done
cp $S/out/eidnara.jsonc.before-own $file
echo "OWN-DONE $(date -u +%T)"
