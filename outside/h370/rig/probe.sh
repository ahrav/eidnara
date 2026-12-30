#!/bin/bash
# probe.sh <lane> <place> <tag>: what a next Pi session at a place is given (seat h370, after seat h342): a new session
# types "hello probe"; the <project-memory> block of its first request is saved, and its size, digest and made-up words printed.
S=/data/tsw/tmp/h370.YO45xI
lane=$1; place=$2; label=probe-$3
cd $S/rig
./st.sh "{\"op\":\"pi\",\"lane\":\"$lane\",\"place\":\"$place\",\"label\":\"$label\"}" > $S/out/blocks/$label.open.json
./st.sh "{\"op\":\"say\",\"label\":\"$label\",\"text\":\"hello probe\"}" > /dev/null
./st.sh "{\"op\":\"told\",\"label\":\"$label\"}" > $S/out/blocks/$label.told.json
./st.sh "{\"op\":\"block\",\"lane\":\"$lane\",\"cell\":\"$label\",\"i\":0,\"save\":\"$S/out/blocks/$label.block.txt\"}" > /dev/null
./st.sh "{\"op\":\"quit\",\"label\":\"$label\"}" > /dev/null
printf '%s: block of %s bytes, sha256 %s, made-up words: %s\n' "$label" "$(wc -c < $S/out/blocks/$label.block.txt)" "$(sha256sum < $S/out/blocks/$label.block.txt | cut -c1-16)" "$(grep -o 'zq[0-9][a-z][0-9]*' $S/out/blocks/$label.block.txt | sort -u | tr '\n' ' ')"
