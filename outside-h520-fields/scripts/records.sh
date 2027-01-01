#!/bin/bash
# records.sh: real records through a gateway with the daemon's own key and through the keyless gateway of keyless.sh
# (needs the view of keyless.sh and the prototype's daemon under $SCR/p2). Prints no byte of a key.
set -u
SCR=$(cat ~/research/outside/scratch-path.txt); cd "$SCR" || exit 1
K="$SCR/keepout/keepout"
ALLOW="/usr /lib64 /etc /proc /dev /sys $SCR/view $SCR/proj $SCR/payload-proto-rel $SCR/eidnara-host.73240e48fd $SCR/home-v $SCR/cfg-v"
bin="$SCR/eidnara-host.73240e48fd"
echo "## records: $(date -u +%H:%M:%S) UTC"
session() { # session <label> <data root> <home> <cfg> <directory> <principal> <lines file> [launcher...]
  local label=$1 root=$2 home=$3 cfg=$4 dir=$5 who=$6 lines=$7; shift 7
  rm -f gwr.in; mkfifo gwr.in
  env -i HOME="$home" XDG_CONFIG_HOME="$cfg" XDG_DATA_HOME="$root" PATH=/usr/bin:/bin "$@" "$bin" gateway < gwr.in > "logs/records-$label.out" 2> "logs/records-$label.err" &
  local pid=$!; exec 7> gwr.in
  printf '{"bind":{"request_id":"b1","versions":[2],"workspace":"ws-a","principal":"%s","host_session":"hs-r","sources":["memory"],"operations":["find","read","write"],"directory":"%s","existing_project":true}}\n' "$who" "$dir" >&7
  sleep 2
  local handle; handle=$(head -1 "logs/records-$label.out" | jq -r '.handle // empty')
  echo "cell $label bind: $(head -1 "logs/records-$label.out" | jq -c 'del(.handle) | {scope: (.scope // null), refusal: (.refusal // null)}')"
  [ -z "$handle" ] && { exec 7>&-; wait "$pid"; rm -f gwr.in; return; }
  while IFS= read -r line; do
    printf "$line\n" "$handle" >&7; sleep 2
  done < "$lines"
  exec 7>&-; wait "$pid"; rm -f gwr.in
  tail -n +2 "logs/records-$label.out" | jq -c 'del(.handle) | if .results then {request_id, results: [.results[] | {key: (.key|.[0:12]), revision}], sources: [.sources[] | {source, outcome}]} elif .content then {request_id, outcome, summary: .content.summary} else . end' | sed "s/^/cell $label: /" | cut -c1-330
}
cat > lines-put-a.txt <<'L'
{"write":{"request_id":"w1","handle":"%s","source":"memory","write_id":"h520-a-1","deadline_ms":5000,"put":{"content":{"category":"decision","summary":"zanzibar h520: the harbor opens at six for project a","rationale":"seat h520"}}}}
{"find":{"request_id":"f1","handle":"%s","query":"zanzibar","sources":["memory"],"limit":8,"deadline_ms":3000}}
L
cat > lines-put-b.txt <<'L'
{"write":{"request_id":"w1","handle":"%s","source":"memory","write_id":"h520-b-1","deadline_ms":5000,"put":{"content":{"category":"decision","summary":"zanzibar h520: the harbor opens at nine for project b","rationale":"seat h520"}}}}
{"find":{"request_id":"f1","handle":"%s","query":"zanzibar","sources":["memory"],"limit":8,"deadline_ms":3000}}
L
session own-key-project-a "$SCR/p2" "$SCR/home-p" "$SCR/cfg-p" "$SCR/proj/a" alice lines-put-a.txt
session own-key-project-b "$SCR/p2" "$SCR/home-p" "$SCR/cfg-p" "$SCR/proj/b" alice lines-put-b.txt
key=$(sed -n 3p logs/records-own-key-project-a.out | jq -r '.results[0].key // empty'); rev=$(sed -n 3p logs/records-own-key-project-a.out | jq -r '.results[0].revision // empty')
cat > lines-domain.txt <<L
{"find":{"request_id":"f1","handle":"%s","query":"zanzibar","sources":["memory"],"limit":8,"deadline_ms":3000}}
{"read":{"request_id":"r1","handle":"%s","source":"memory","key":"$key","revision":$rev,"deadline_ms":3000}}
{"write":{"request_id":"w2","handle":"%s","source":"memory","write_id":"h520-a-2","deadline_ms":5000,"put":{"content":{"category":"decision","summary":"zanzibar h520: written through the narrowed key","rationale":"seat h520"}}}}
{"find":{"request_id":"f2","handle":"%s","query":"zanzibar","sources":["memory"],"limit":8,"deadline_ms":3000}}
L
session domain-narrowed-project-a "$SCR/view" "$SCR/home-v" "$SCR/cfg-v" "$SCR/proj/a" alice lines-domain.txt $K $ALLOW --
session domain-narrowed-project-b "$SCR/view" "$SCR/home-v" "$SCR/cfg-v" "$SCR/proj/b" alice lines-domain.txt $K $ALLOW --
rm -f lines-put-a.txt lines-put-b.txt lines-domain.txt
echo "## records: done $(date -u +%H:%M:%S) UTC"
