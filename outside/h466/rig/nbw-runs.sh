#!/usr/bin/env bash
# nbw-runs.sh: on one daemon of the tip's build and a store of its own (root g), a neighbour workspace writes one
# statement every 100 ms: alone for 30 s, then beside the bound's 8,192 lines sent over one held route at 256 lines a
# commit, then beside the same lines at one line a commit, then alone again (seat h466).
export PATH=/opt/node/line-24/bin:$PATH
S=/data/tsw/tmp/h466.Y7dddt
cd $S/rig || exit 1
out=$S/out/nbw; mkdir -p $out; rm -f $out/stop-*
bun nb.ts g w-nb-g 50
(sleep 30; touch $out/stop-alone1) & bun nbw.ts g w-nb-g alone1 $out/stop-alone1 $out/alone1.json
( $S/rig/onroute.sh g w-g-256 8192 256 e256 > $out/import-256.json; touch $out/stop-256 ) & bun nbw.ts g w-nb-g by256 $out/stop-256 $out/by256.json; cat $out/import-256.json
( $S/rig/onroute.sh g w-g-1 8192 1 e001 > $out/import-1.json; touch $out/stop-1 ) & bun nbw.ts g w-nb-g by1 $out/stop-1 $out/by1.json; cat $out/import-1.json
(sleep 30; touch $out/stop-alone2) & bun nbw.ts g w-nb-g alone2 $out/stop-alone2 $out/alone2.json
echo done > $S/nbw.done
