#!/bin/sh
# Seat h231: the six sentences of the six scopes, each by the seeding road that fits it best, plus a seventh for the
# second team. One organization (acme), two teams (red: ana, cyd; blue: ben, cyd), one project both teams share
# (orchard, a directory with .git), a task inside the project (pruning: ana, cyd), a shared pool (ana, ben).
H=/data/tsw/tmp/h231.N8lkxi/host.sh
P=/data/tsw/tmp/h231.N8lkxi/w/orchard
seed() { printf '%s\n   -> ' "$1"; "$H" gateway --seed "$1"; echo "   exit=$?"; }

# personal: ana's own record inside the project (the build's scope word `principal`)
seed '{"workspace":"acme/orchard","directory":"'"$P"'","existing_project":true,"author":"ana","own":true,"write":{"put":{"name":"s-personal","memory":{"category":"PREFERENCE","summary":"zorvex personal: ana prefers tabs over spaces","rationale":"","source_kind":"user","lineage":"h231"}}}}'
# task: a workspace id the host invents for the task, written in ana's name
seed '{"workspace":"acme/task-pruning","author":"ana","write":{"put":{"name":"s-task","memory":{"category":"FACT","summary":"zorvex task: the pruning task keeps its ladder in bay four","rationale":"","source_kind":"user","lineage":"h231"}}}}'
# project: the existing project at the directory, written in ben's name
seed '{"workspace":"acme/orchard","directory":"'"$P"'","existing_project":true,"author":"ben","write":{"put":{"name":"s-project","memory":{"category":"FACT","summary":"zorvex project: the orchard project ships on Thursdays","rationale":"","source_kind":"user","lineage":"h231"}}}}'
# team red: a workspace id the host invents for the team, written in cyd's name
seed '{"workspace":"acme/team-red","author":"cyd","write":{"put":{"name":"s-team","memory":{"category":"FACT","summary":"zorvex team: team red reviews before noon and indents with spaces","rationale":"","source_kind":"user","lineage":"h231"}}}}'
# team blue: the second team, written in ben's name
seed '{"workspace":"acme/team-blue","author":"ben","write":{"put":{"name":"s-team-blue","memory":{"category":"FACT","summary":"zorvex teamblue: team blue deploys from the east shed","rationale":"","source_kind":"user","lineage":"h231"}}}}'
# shared: a pool that ana and ben share across the teams, written in ben's name
seed '{"workspace":"acme/shared-ana-ben","author":"ben","write":{"put":{"name":"s-shared","memory":{"category":"FACT","summary":"zorvex shared: the borrowed scale goes back on the ninth","rationale":"","source_kind":"user","lineage":"h231"}}}}'
# organization: seeded before this script, in nobody's name:
# {"workspace":"acme/org","write":{"put":{"name":"s-organization","memory":{"category":"FACT","summary":"zorvex organization: acme closes its books on the last Friday","rationale":"","source_kind":"user","lineage":"h231"}}}}
