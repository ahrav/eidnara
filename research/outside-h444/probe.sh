#!/bin/bash
# usage: probe.sh <probe directory name> [variant] -> one line for the second provider (under the variant) and one for the scripted provider
# Outside seat h444. A probe is a case file of the seat's own, run through the crate's public interface on both providers.
export PATH=/opt/node/line-24/bin:$PATH
here=/data/tsw/checkout/research/outside-h444
S=$(cat /home/tsw/research/outside/scratch-path.txt)
p=$1; mut=$2
B=$(mktemp -d -p "$S" probe.XXXXXX)
SECOND_MUT=$mut /data/tsw/checkout/target/debug/second-provider second $here/provider.ts $here/probes/$p "outside-h444 probe $p $mut" "$B" > $here/runs/probe-$p-second${mut:+-$mut}.json 2> $here/runs/probe-$p-second${mut:+-$mut}.err
/data/tsw/checkout/target/debug/second-provider scripted $here/probes/$p "outside-h444 probe $p" > $here/runs/probe-$p-scripted.json 2> $here/runs/probe-$p-scripted.err
rm -rf "$B"
for who in second${mut:+-$mut} scripted; do
  f=$here/runs/probe-$p-$who.json
  if [ -s "$f" ]; then jq -r --arg who "$who" --arg p "$p" '.cases[] | "\($p)\t\($who)\t\(.result)\t\(if .result=="fail" then "step \(.step): \(.reason[0:330])" else "" end)"' "$f"; else printf '%s\t%s\trefused\t%s\n' "$p" "$who" "$(tail -1 $here/runs/probe-$p-$who.err | cut -c1-300)"; fi
done
