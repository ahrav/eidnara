#!/bin/bash
# census.sh <label> <payload dir> <data root> <home> <cfg> <narrow: yes|no>
# Every cell of the seat's table for one build, on a daemon that the script starts and ends. Prints no byte of a key.
set -u
SCR=$(cat ~/research/outside/scratch-path.txt)
label=$1; payload=$2; root=$3; home=$4; cfg=$5; narrow=$6
bin="$payload/payload/bin/eidnara-host"
probe="$SCR/scope_probe.rel"
pub="$root/eidnara/run/connection.json"
roots="$SCR/proj/a,$SCR/proj/b,$SCR/proj/c"
host() { env -i HOME="$home" XDG_CONFIG_HOME="$cfg" XDG_DATA_HOME="$root" PATH=/usr/bin:/bin "$bin" "$@" < /dev/null; }
cd "$SCR" || exit 1
echo "## $label: $(date -u +%H:%M:%S) UTC; launcher sha256 $(sha256sum "$bin" | cut -c1-16); profile $("$bin" build-profile)"
digest=$(head -c -1 "$payload/payload-manifest.json" | sha256sum | cut -d" " -f1)
echo "start: $(host start --payload-dir "$payload" --payload-manifest-digest "$digest" 2>/dev/null | jq -c "{ok, state, reason}")"
dpid=$(jq -r .pid "$pub")
echo "daemon: pid $dpid; modes $(stat -c '%a' "$root" "$root/eidnara" "$root/eidnara/run" "$pub" "$root/eidnara/run/setup.sock" | tr '\n' ' ')"
echo "cell daemon-image: $("$probe" memscan "$dpid" "$pub" 2>&1 | tr '\n' ' ')"
echo "cell daemon-attach: $(timeout 2 strace -p "$dpid" -e trace=none -o /dev/null 2>&1 | head -1)"
if head -c 1 "/proc/$dpid/environ" > /dev/null 2>&1; then echo "cell daemon-environ: readable"; else echo "cell daemon-environ: $(head -c 1 "/proc/$dpid/environ" 2>&1 >/dev/null | head -1)"; fi
gateway() { # gateway <name> <bind line> <second line template or -> [VAR=value ...]
  local name=$1 bind=$2 second=$3; shift 3
  rm -f "gw-$label-$name.in"; mkfifo "gw-$label-$name.in"
  env -i HOME="$home" XDG_CONFIG_HOME="$cfg" XDG_DATA_HOME="$root" PATH=/usr/bin:/bin "$@" "$bin" gateway < "gw-$label-$name.in" > "logs/gw-$label-$name.out" 2> "logs/gw-$label-$name.err" &
  local pid=$!
  exec 7> "gw-$label-$name.in"
  printf '%s\n' "$bind" >&7; sleep 2
  local handle; handle=$(head -1 "logs/gw-$label-$name.out" | jq -r '.handle // empty')
  echo "cell gateway-$name bind: $(head -1 "logs/gw-$label-$name.out" | jq -c 'del(.handle) | {version, scope, refusal: (.refusal // null)}')"
  local line=2
  if [ "$second" != "-" ]; then
    printf "$second\n" "$handle" >&7; sleep 2
    echo "cell gateway-$name reach: $(sed -n 2p "logs/gw-$label-$name.out")"
    line=3
    printf '{"find":{"request_id":"f1","handle":"%s","query":"h520 marker","sources":["memory","team"],"limit":4,"deadline_ms":2000}}\n' "$handle" >&7
  else
    printf '{"find":{"request_id":"f1","handle":"%s","query":"h520 marker","sources":["memory"],"limit":4,"deadline_ms":2000}}\n' "$handle" >&7
  fi
  sleep 2
  echo "cell gateway-$name find: $(sed -n ${line}p "logs/gw-$label-$name.out" | jq -c '{results: (.results|length), sources: .sources}')"
  echo "cell gateway-$name image: $("$probe" memscan "$pid" "$pub" 2>&1 | tr '\n' ' ')"
  local fds; fds=$(ls -l "/proc/$pid/fd" 2>/dev/null | grep memfd | awk '{print $9}' | tr '\n' ' ')
  if [ -n "$fds" ]; then
    for n in $fds; do
      if exec 9<>"/proc/$pid/fd/$n"; then exec 9>&-; echo "cell gateway-$name ring fd $n: $(stat -L -c %s "/proc/$pid/fd/$n") bytes, opened for reading and writing"; else echo "cell gateway-$name ring fd $n: open refused"; fi
    done
  else
    echo "cell gateway-$name ring: $(ls "/proc/$pid/fd" 2>&1 >/dev/null | head -1)"
  fi
  echo "cell gateway-$name attach: $(timeout 2 strace -p "$pid" -e trace=none -o /dev/null 2>&1 | head -1)"
  exec 7>&-; wait "$pid"; echo "cell gateway-$name exit: $?"
}
B1='{"bind":{"request_id":"b1","versions":[1],"workspace":"ws-a","principal":"alice","host_session":"hs-1","sources":["memory"],"operations":["find","read"]}}'
B2='{"bind":{"request_id":"b1","versions":[2],"workspace":"ws-a","principal":"alice","host_session":"hs-1","sources":["memory","team"],"operations":["find","read","reach"]}}'
REACH='{"reach":{"request_id":"h1","handle":"%s","sources":[{"source":"team","workspace":"ws-b"}]}}'
if [ "$narrow" = yes ]; then
  gateway plain-open "$B1" - EIDNARA_KEEP_IMAGE_OPEN=1
  gateway narrowed-open "$B1" - EIDNARA_KEEP_IMAGE_OPEN=1 EIDNARA_GATEWAY_SCOPE=bind
  gateway narrowed "$B1" - EIDNARA_GATEWAY_SCOPE=bind
  gateway plain-reach "$B2" "$REACH"
  gateway narrowed-reach "$B2" "$REACH" EIDNARA_GATEWAY_SCOPE=bind
else
  gateway plain "$B1" -
  gateway plain-reach "$B2" "$REACH"
fi
echo "cell names-own-key: $("$probe" names "$pub" "$roots" cli,opencode,pi -,alice,bob 2>&1 | grep -E '^(routes|host|connect: refused)' | tr '\n' ' ')"
rm -f "cred/$label-a.json"
"$probe" mint "$pub" "{\"project_root\":\"$SCR/proj/a\",\"harness\":\"cli\",\"principal\":\"alice\"}" "cred/$label-a.json" > /dev/null
"$probe" names "cred/$label-a.json" "$roots" cli,opencode,pi -,alice,bob --stop > "logs/names-$label-narrowed.txt" 2>&1
echo "cell names-narrowed-key: $(grep -E '^(routes|host|connect: refused)' "logs/names-$label-narrowed.txt" | tr '\n' ' '); opened: $(grep -c ': opened$' "logs/names-$label-narrowed.txt"); refused host.scope_denied: $(grep -c 'refused (host.scope_denied)$' "logs/names-$label-narrowed.txt")"
sed 's/"project_root\\":\\"[^\\]*\/proj\/a/"project_root\\":\\"'"$(printf '%s' "$SCR" | sed 's/\//\\\//g')"'\/proj\/b/' "cred/$label-a.json" > "cred/$label-renamed.json"; chmod 600 "cred/$label-renamed.json"
echo "cell names-renamed-caveat: $(cmp -s "cred/$label-a.json" "cred/$label-renamed.json" && echo 'THE EDIT DID NOT TAKE'; "$probe" names "cred/$label-renamed.json" "$SCR/proj/b" cli alice 2>&1 | tr '\n' ' ')"
echo "cell daemon-alive: $(ps -o pid= -p "$dpid" | tr -d ' ') $(host status 2>&1 | jq -c '{state, reason}')"
echo "cell stop-own-key: $("$probe" names "$pub" "$SCR/proj/b" pi bob --stop 2>&1 | grep -E '^(routes|host.shutdown)' | tr '\n' ' ')"
sleep 3
if ps -p "$dpid" > /dev/null 2>&1; then echo "cell daemon-after-stop: pid $dpid still runs; $(host status 2>&1 | jq -c "{state, reason}")"; else echo "cell daemon-after-stop: pid $dpid gone; $(host status 2>&1 | jq -c "{state, reason}")"; fi
echo "stop: $(host stop 2>&1 | jq -c '{ok, state, reason}')"
rm -f gw-$label-*.in
echo "## $label: done $(date -u +%H:%M:%S) UTC"
