#!/bin/bash
# probe2.sh <alpha|beta> <tag> [pi|oc|both] [place]: probe.sh for the second data root r2 (lanes pra2, prb2).
S=/data/tsw/tmp/h342.zRFFH2
ws=$1; tag=$2; which=${3:-both}; place=${4:-$S/w/$ws}
lane=pra2; [ "$ws" = beta ] && lane=prb2
cd $S/rig
one() {
  kind=$1; label=probe2-$ws-$kind-$tag
  ./st.sh "{\"op\":\"$kind\",\"lane\":\"$lane\",\"place\":\"$place\",\"label\":\"$label\"}" > $S/out/blocks/$label.open.json
  ./st.sh "{\"op\":\"say\",\"label\":\"$label\",\"text\":\"hello probe\"}" > /dev/null
  ./st.sh "{\"op\":\"told\",\"label\":\"$label\"}" > $S/out/blocks/$label.told.json
  ./st.sh "{\"op\":\"block\",\"lane\":\"$lane\",\"cell\":\"$label\",\"i\":0,\"save\":\"$S/out/blocks/$label.block.txt\"}" > /dev/null
  ./st.sh "{\"op\":\"quit\",\"label\":\"$label\"}" > /dev/null
  printf '%s %s bytes sha256 %s rules %s\n' "$label" "$(wc -c < $S/out/blocks/$label.block.txt)" "$(sha256sum < $S/out/blocks/$label.block.txt | cut -c1-16)" "$(grep -o 'zq[0-9][a-z][0-9]*' $S/out/blocks/$label.block.txt | sort -u | tr '\n' ' ')"
}
[ "$which" = oc ] || one pi
[ "$which" = pi ] || one oc
