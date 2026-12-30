#!/bin/bash
# collect.sh <out dir>: the small records of the run, as they stand under results/: each life's answers without the
# Pi work directory and without the neighbour's files (equal to the base in every life; neighbour.txt holds the sums),
# the base's own records, the probes, and the facts that the tables are written from.
set -euo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
out="$1"; rm -rf "$out"; mkdir -p "$out/tip" "$out/proto" "$out/base"
lives="e0 r1 x1 d1 d2 s1 s2 ds1 ds2"
for life in $lives; do
  for pair in "tip:$SCR/tip/$life" "proto:$SCR/ans/p-$life"; do
    kind="${pair%%:*}"; from="${pair#*:}"; to="$out/$kind/$life"; mkdir -p "$to"
    find "$from" -maxdepth 1 -type f ! -name 'zeta-*' -exec cp {} "$to/" \;
    tag="$(basename "$from")"
    cp "$from/pi/fresh-$tag.extract-requests.json" "$to/fresh.extract-requests.json"
  done
done
cp "$SCR/ans/base"/zeta-* "$out/base/"
cp "$SCR/life/b0-acme/first.log" "$out/base/first-acme.log"; cp "$SCR/life/b0-zeta/first.log" "$out/base/first-zeta.log"
cp "$SCR/life/b0-acme/keys.tsv" "$out/base/keys-acme.tsv"
"$TOOLS/scan.sh" "$SCR/snap/base" kesh > "$out/base/scan.tsv"
cp -r "$SCR/ans/probes" "$out/probes"
# the lives in which the first holder returned with its own session files
mkdir -p "$out/return"
for life in e0 x1 d1 d2 s1 s2 ds1 ds2 new; do
  to="$out/return/$life"; mkdir -p "$to"
  find "$SCR/ans/t-$life" -maxdepth 1 -type f ! -name 'zeta-*' ! -name 'return.txt' -exec cp {} "$to/" \;
done
"$TOOLS/return-facts.sh" "$SCR/ans" t-e0 t-x1 t-d1 t-d2 t-s1 t-s2 t-ds1 t-ds2 t-new > "$out/facts-return.tsv"
cp "$SCR/life/b0-acme/pi/main1.out.json" "$out/base/first-acme-main1.out.json"; cp "$SCR/life/b0-zeta/pi/zmain1.out.json" "$out/base/first-zeta-zmain1.out.json"
"$TOOLS/table.sh" "$SCR/tip" $lives > "$out/facts-tip.tsv"
"$TOOLS/table.sh" "$SCR/ans" $(for life in $lives; do printf 'p-%s ' "$life"; done) > "$out/facts-proto.tsv"
du -sh "$out"
