#!/bin/bash
# steps.sh: the lines of the walk's steps against a pinned build that the README's block has started and whose
# seeding marker stands. It prints what it sends and what comes back.
# usage: steps.sh <contract directory: holds build/ and data/> <directory of client/> [<suffix of the workspace ids>]
contract=$1; client=$2; sfx=${3:-$(date +%s)}
export XDG_DATA_HOME="$contract/data"
[ -d "$contract/config" ] && export XDG_CONFIG_HOME="$contract/config"
host() { "$contract/build/payload/bin/eidnara-host" "$@"; }
seed() { echo "\$ host gateway --seed '$1'"; host gateway --seed "$1" 2>&1; echo "(status $?)"; }
mem() { printf '{"category":"FACT","summary":"%s","rationale":"%s","source_kind":"assistant","lineage":"eidnara_memory"}' "$1" "$2"; }
lines() { # $1 = file of request lines; HANDLE stands for the bound handle
  (cd "$client" && bun run lines.ts "$1" "$contract/build/payload/bin/eidnara-host" gateway 2>/dev/null) | sed -E 's/"handle":"[0-9a-f]{64}"/"handle":"…"/g'
}
tmp=$(mktemp -d "${TMPDIR:-/tmp}/h133-steps.XXXXXX"); trap 'rm -rf "$tmp"' EXIT
ws="ws-$sfx"
bind() { printf '{"bind":{"request_id":"b-1","versions":[1],"workspace":"%s","principal":"p-1","host_session":"s-1","sources":["memory"],"operations":["find","read"]%s}}\n' "$1" "$2"; }
read_() { printf '{"read":{"request_id":"%s","handle":"HANDLE","source":"memory","key":"%s","revision":%s,"deadline_ms":5000}}\n' "$1" "$2" "$3"; }
find_() { printf '{"find":{"request_id":"%s","handle":"HANDLE","query":"%s","sources":["memory"],"limit":8,"deadline_ms":5000}}\n' "$1" "$2"; }

echo "=== step: correct and retire (README lines 441 to 487; the contract's keys and revisions)"
out=$(seed '{"workspace":"'"$ws"'","existing_project":false,"write":{"put":{"name":"first","memory":'"$(mem 'the harbor opens at six' '')"'}}}'); echo "$out"
K1=$(echo "$out" | grep '^{"object_id"' | grep -o 'mem_[0-9a-f]*')
out=$(seed '{"workspace":"'"$ws"'","existing_project":false,"write":{"correct":{"predecessor":{"object_id":"'"$K1"'","revision":1},"memory":'"$(mem 'the harbor opens at seven' 'winter hours')"'}}}'); echo "$out"
K2=$(echo "$out" | grep '^{"object_id"' | grep -o 'mem_[0-9a-f]*')
echo "--- the key the put printed: $K1; the object_id the correct printed: $K2"
{ bind "$ws" ''; find_ f-1 harbor; read_ r-1 "$K1" 1; read_ r-2 "$K1" 2; read_ r-3 "$K2" 2; read_ r-4 "$K2" 1; } > "$tmp/a.in"
lines "$tmp/a.in"
echo "--- the pair that Find and Read answer, given as the latest head"
seed '{"workspace":"'"$ws"'","existing_project":false,"write":{"correct":{"predecessor":{"object_id":"'"$K1"'","revision":2},"memory":'"$(mem 'the harbor opens at eight' '')"'}}}'
seed '{"workspace":"'"$ws"'","existing_project":false,"write":{"retire":{"memory":{"object_id":"'"$K1"'","revision":2}}}}'
echo "--- the pair the correct printed"
out=$(seed '{"workspace":"'"$ws"'","existing_project":false,"write":{"correct":{"predecessor":{"object_id":"'"$K2"'","revision":2},"memory":'"$(mem 'the harbor opens at eight' '')"'}}}'); echo "$out"
K3=$(echo "$out" | grep '^{"object_id"' | grep -o 'mem_[0-9a-f]*')
seed '{"workspace":"'"$ws"'","existing_project":false,"write":{"retire":{"memory":{"object_id":"'"$K3"'","revision":3}}}}'
{ bind "$ws" ''; find_ f-2 harbor; read_ r-5 "$K1" 3; } > "$tmp/b.in"
lines "$tmp/b.in"

echo; echo "=== step: a workspace mapped to an existing project (the contract's section on Bind)"
proj="$tmp/proj"; mkdir -p "$proj/.git" "$proj/sub"
seed '{"workspace":"'"$ws"'-m","directory":"'"$proj"'/sub","existing_project":true,"write":{"put":{"name":"p1","memory":'"$(mem 'the lighthouse keeper sleeps at noon' '')"'}}}' | sed "s|$tmp|<tmp>|g"
for try in "another workspace id, mapped to the project's root|$ws-other|,\"directory\":\"$proj\",\"existing_project\":true" \
           "the same workspace id, mapped to a subdirectory|$ws-m|,\"directory\":\"$proj/sub\",\"existing_project\":true" \
           "the same workspace id, the directory and no statement|$ws-m|,\"directory\":\"$proj/sub\"" \
           "the unmapped workspace's id, mapped to the project through ..|$ws|,\"directory\":\"$proj/sub/../sub\",\"existing_project\":true" \
           "a directory that does not resolve|$ws-m|,\"directory\":\"$proj/nope\",\"existing_project\":true" \
           "the home directory|$ws-m|,\"directory\":\"$HOME\",\"existing_project\":true"; do
  IFS='|' read -r name id rest <<< "$try"
  echo "--- $name"
  { bind "$id" "$rest"; find_ f-1 'lighthouse harbor'; } > "$tmp/c.in"
  lines "$tmp/c.in" | sed "s|$tmp|<tmp>|g; s|$HOME|<home>|g"
done
