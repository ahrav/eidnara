#!/bin/bash
# busy.sh: the neighbour's 80 rules, one after the other in its two open sessions (seat h342, act 7).
S=/data/tsw/tmp/h342.zRFFH2
cd $S/rig
for i in $(seq 1 40); do
  ./st.sh "{\"op\":\"say\",\"label\":\"b-pi-1\",\"text\":\"We always keep beta rule number $i in Pi zq2c$i.\"}" > /dev/null
  ./st.sh "{\"op\":\"say\",\"label\":\"b-oc-1\",\"text\":\"We always keep beta rule number $i in OpenCode zq2d$i.\"}" > /dev/null
done
date -u +%H:%M:%S > $S/out/busy.done
