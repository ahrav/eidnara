#!/bin/bash
# Finding 1 of seat h338: a person's own record is served to another person once its scope has lost its `entity` term.
# Plain shell over the staged release build of the default branch (37c95f531); the tool mode stands in for a host, since it needs no handle.
set -u
SCR=/data/tsw/tmp/h338.uGLxpp
root=$SCR/f1
build=${H338_BUILD:-build}
bin=$SCR/$build/payload/bin/eidnara-host
host() { env -i PATH=/usr/bin:/bin HOME=$SCR/home XDG_CONFIG_HOME=$SCR/cfg XDG_DATA_HOME=$root "$bin" "$@"; }
launch() { printf '{"request_id":"launch","versions":[1,2],"workspace":"proj","principal":"%s","host_session":"t-%s","sources":["memory"],"operations":["find","read"]}' "$1" "$1"; }
hello='{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"h338","version":"0"}}}'
ready='{"jsonrpc":"2.0","method":"notifications/initialized"}'
find_as() { printf '%s\n' "$hello" "$ready" '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"memory_find","arguments":{"query":"tabs spaces","sources":["memory"],"limit":8}}}' | host gateway --tools "$(launch "$1")" 2>/dev/null | jq -c 'select(.id==1) | .result.structuredContent'; }
read_as() { printf '%s\n' "$hello" "$ready" "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/call\",\"params\":{\"name\":\"memory_read\",\"arguments\":{\"source\":\"memory\",\"key\":\"$2\",\"revision\":1}}}" | host gateway --tools "$(launch "$1")" 2>/dev/null | jq -c 'select(.id==1) | .result.structuredContent'; }
rm -rf "$root"; mkdir -m 700 "$root"
host start --payload-dir $SCR/$build --payload-manifest-digest "$(cat $SCR/rig/digest-$build.txt)" < /dev/null | jq -c '{state,reason}'
touch "$root/eidnara/portable-seeding.marker"
echo "## seed: one record of the project, one of aun's own"
host gateway --seed '{"workspace":"proj","existing_project":false,"write":{"put":{"name":"shared-1","memory":{"category":"DECISION","summary":"the project indents with spaces","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}}}}'
own=$(host gateway --seed '{"workspace":"proj","existing_project":false,"author":"aun","own":true,"write":{"put":{"name":"own-1","memory":{"category":"PREFERENCE","summary":"aun prefers tabs in her own scratch files","rationale":"","source_kind":"user","lineage":"eidnara_memory"}}}}')
echo "$own"; key=$(echo "$own" | jq -r .object_id)
echo "## before: bex's Find and her Read of aun's key"
find_as bex
read_as bex "$key"
echo "## before: workspace show"
host workspace show --workspace proj
host stop | jq -c '{state}'
echo "## the damage: the scope of aun's own records loses the row of its entity term"
sqlite3 "$root/eidnara/context/kernel/kernel.sqlite" "select scope_id, ordinal, dimension, operator, substr(exact_value,1,28) from scope_term order by 1,2; delete from scope_term where dimension='entity'; select 'rows deleted: ' || changes();"
host start < /dev/null | jq -c '{state,reason}'
echo "## after: bex's Find and her Read of aun's key"
find_as bex
read_as bex "$key"
echo "## after: aun's Find"
find_as aun
echo "## after: workspace show"
host workspace show --workspace proj
host stop | jq -c '{state}'
rm -rf "$root"
