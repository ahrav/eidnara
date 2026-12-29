#!/bin/sh
# Seat h231: the order and the cut of one Find over several scopes. A word of its own (vintrel), so the six sentences
# of the first run stay as they are. First ana's own preference in the project, then team red's contrary rule, then
# 33 newer notes of the organization that hold the word and say nothing of indentation.
H=/data/tsw/tmp/h231.N8lkxi/host.sh
P=/data/tsw/tmp/h231.N8lkxi/w/orchard
seed() { "$H" gateway --seed "$1" > /dev/null || echo "seed failed: $1"; }
seed '{"workspace":"acme/orchard","directory":"'"$P"'","existing_project":true,"author":"ana","own":true,"write":{"put":{"name":"v-personal","memory":{"category":"PREFERENCE","summary":"vintrel personal: ana indents with tabs","rationale":"","source_kind":"user","lineage":"h231"}}}}'
seed '{"workspace":"acme/team-red","author":"cyd","write":{"put":{"name":"v-team","memory":{"category":"FACT","summary":"vintrel team: team red indents with spaces","rationale":"","source_kind":"user","lineage":"h231"}}}}'
n=1
while [ "$n" -le 33 ]; do
    seed '{"workspace":"acme/org","write":{"put":{"name":"v-org-'"$n"'","memory":{"category":"FACT","summary":"vintrel organization: acme style note '"$n"' says nothing of indentation","rationale":"","source_kind":"user","lineage":"h231"}}}}'
    n=$((n + 1))
done
echo "seeded: 1 own record of ana in the project, 1 record of team red, 33 newer records of the organization"
