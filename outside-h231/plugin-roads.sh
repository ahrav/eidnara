#!/bin/sh
# Seat h231: the sentence the source fears, by the roads of a plugin's route, on the release daemon.
# Cells: harness (pi, opencode) by naming (anon: the route names nobody, the default; named: the route names ana).
# Roads: typed (a typed message, captured with a scripted extraction) and tool (one insert as the memory tool writes).
# Readers: a second session of the writer's own naming, ben's and cyd's sessions that name them, and a session that
# names nobody; each makes one pass (the block) and one read of the explicit-search surface (the tool's list).
S=/data/tsw/tmp/h231.N8lkxi
PB=$S/probe-target/debug/h231-probe
P=$S/w/orchard
run() { echo "\$ h231-probe <root> <project> $*"; "$PB" "$S/d" "$P" "$@"; }

for cell in "pi anon -" "pi named ana" "opencode anon -" "opencode named ana"; do
    set -- $cell; harness=$1; naming=$2; principal=$3
    tag=$(echo "$harness$naming" | sed 's/opencode/oc/')
    echo "=== cell $tag: harness=$harness, the writer's route names ${principal}"
    if [ "$tag" != pianon ]; then
        run typed "$harness" "ana-$tag-w" "$principal" "I prefer tabs over spaces in my own files, tabmark typed$tag." "I prefer tabs over spaces in my own files, tabmark typed$tag." PROJECT_RULES
    else
        echo "(typed for pianon was sent in the run before this script: see run2-typed-pianon.log)"
    fi
    run tool "$harness" "ana-$tag-t" "$principal" "mem_h231tool$tag" "ana prefers tabs over spaces, tabmark tool$tag" PROJECT_RULES
done

for cell in "pi anon -" "pi named ana" "opencode anon -" "opencode named ana"; do
    set -- $cell; harness=$1; naming=$2; principal=$3
    tag=$(echo "$harness$naming" | sed 's/opencode/oc/')
    for reader in "ana2 $principal" "ben ben" "cyd cyd" "nobody -"; do
        set -- $reader; who=$1; as=$2
        for road in typed tool; do
            echo "=== read cell=$tag road=$road reader=$who (route names $as)"
            run pass "$harness" "$who-$tag-$road-p" "$as" "tabmark $road$tag"
            run list "$harness" "$who-$tag-$road-l" "$as" "tabmark $road$tag"
        done
    done
done
