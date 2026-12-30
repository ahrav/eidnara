#!/bin/bash
# Packs what a run left (records/, scores.json, report/, work.json and its log) into runs/<name>.tar.xz beside this file,
# for each run directory named. Seat h334 (explore, system).
#
#   keep-runs.sh <root> [<root> ...]      # a root holds r/<name>/ and logs/<name>.log
set -eu
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$here/runs"
for root in "$@"; do
    for dir in "$root"/r/*/; do
        name=$(basename "$dir")
        [ -f "$dir/scores.json" ] || continue
        stage=$(mktemp -d "$root/keep.XXXXXX")
        mkdir "$stage/$name"
        cp -r "$dir/records" "$dir/scores.json" "$dir/report" "$dir/work.json" "$stage/$name/"
        cp "$root/logs/$name.log" "$stage/$name/run.log"
        tar -C "$stage" -cJf "$here/runs/$name.tar.xz" "$name"
        rm -rf "$stage"
    done
done
ls "$here/runs" | wc -l
du -sh "$here/runs"
