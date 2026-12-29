#!/bin/sh
# Seat h231: a wide scope with many records, for the budget of one Find over several scopes: N records of a workspace
# of its own (acme/org-big), seeded in nobody's name, eight seeding processes at a time.
# usage: sh seed-big.sh <last index> [first index]
H=/data/tsw/tmp/h231.N8lkxi/host.sh
count=${1:-20000}
start=${2:-1}
one() {
    "$H" gateway --seed '{"workspace":"acme/org-big","write":{"put":{"name":"big-'"$1"'","memory":{"category":"FACT","summary":"brindlow organization: acme archive note '"$1"' on shelving, ledgers and keys","rationale":"","source_kind":"user","lineage":"h231"}}}}' > /dev/null 2>&1 || echo "failed $1"
}
i=$start
while [ "$i" -le "$count" ]; do
    j=0
    while [ "$j" -lt 8 ] && [ "$i" -le "$count" ]; do
        one "$i" &
        i=$((i + 1))
        j=$((j + 1))
    done
    wait
done
echo "seeded $count records into acme/org-big"
