#!/bin/bash
# What `workspace delete-memory` answers for a workspace of three seeded records, and what a second call answers.
set -u
SCR=/data/tsw/tmp/h338.uGLxpp
root=$SCR/del
bin=$SCR/build/payload/bin/eidnara-host
host() { env -i PATH=/usr/bin:/bin HOME=$SCR/home XDG_CONFIG_HOME=$SCR/cfg XDG_DATA_HOME=$root "$bin" "$@"; }
rm -rf "$root"; mkdir -m 700 "$root"
host start --payload-dir $SCR/build --payload-manifest-digest "$(cat $SCR/rig/digest-build.txt)" < /dev/null | jq -c '{state,reason}'
touch "$root/eidnara/portable-seeding.marker"
for n in 1 2 3; do host gateway --seed "{\"workspace\":\"ws-team\",\"existing_project\":false,\"write\":{\"put\":{\"name\":\"t-$n\",\"memory\":{\"category\":\"DECISION\",\"summary\":\"quorvane team note $n\",\"rationale\":\"\",\"source_kind\":\"assistant\",\"lineage\":\"eidnara_memory\"}}}}"; done
host workspace show --workspace ws-team
for try in 1 2 3; do
  echo "## delete-memory, call $try"
  host workspace delete-memory --workspace ws-team --operator h338; echo "exit=$?"
  host workspace show --workspace ws-team
  sleep 2
done
host stop | jq -c '{state}'
rm -rf "$root"
