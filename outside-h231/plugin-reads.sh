#!/bin/sh
# Seat h231: the reads of plugin-roads.sh alone, with no write, for a second build over the same store.
S=/data/tsw/tmp/h231.N8lkxi
PB=$S/probe-target/debug/h231-probe
P=$S/w/orchard
run() { echo "\$ h231-probe <root> <project> $*"; "$PB" "$S/d" "$P" "$@"; }
for cell in "pi anon -" "pi named ana" "opencode anon -" "opencode named ana"; do
    set -- $cell; harness=$1; naming=$2; principal=$3
    tag=$(echo "$harness$naming" | sed 's/opencode/oc/')
    for reader in "ana2 $principal" "ben ben" "cyd cyd" "nobody -"; do
        set -- $reader; who=$1; as=$2
        for road in typed tool; do
            echo "=== read cell=$tag road=$road reader=$who (route names $as)"
            run pass "$harness" "$who-$tag-$road-p2" "$as" "tabmark $road$tag"
            run list "$harness" "$who-$tag-$road-l2" "$as" "tabmark $road$tag"
        done
    done
done
