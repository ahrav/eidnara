#!/bin/bash
# keyless.sh: a gateway that never holds the daemon's key. Needs the prototype's daemon under $SCR/p2 and the tip's
# under $SCR/t2, both running. Prints no byte of a key.
set -u
SCR=$(cat ~/research/outside/scratch-path.txt)
cd "$SCR" || exit 1
K="$SCR/keepout/keepout"
probe="$SCR/scope_probe.rel"
proto="$SCR/payload-proto-rel/payload/bin/eidnara-host"
tip="$SCR/payload-tip-rel/payload/bin/eidnara-host"
ALLOW="/usr /lib64 /etc /proc /dev /sys $SCR/view $SCR/proj $SCR/payload-proto-rel $SCR/scope_probe.rel $SCR/home-v $SCR/cfg-v"
echo "## keyless: $(date -u +%H:%M:%S) UTC; kernel $(uname -r); lsm $(cat /sys/kernel/security/lsm)"
rm -rf view home-v cfg-v cred/view-a.json
mkdir -m 700 -p view view/eidnara view/eidnara/run home-v cfg-v
ln p2/eidnara/run/setup.sock view/eidnara/run/setup.sock
"$probe" mint p2/eidnara/run/connection.json "{\"module\":\"context\",\"project_root\":\"$SCR/proj/a\",\"harness\":\"cli\",\"principal\":\"alice\"}" cred/view-a.json
(umask 077; jq -c --arg s "$SCR/view/eidnara/run/setup.sock" '.setup_socket = $s' cred/view-a.json > view/eidnara/run/connection.json)
echo "view: $(find view -printf '%M %n %p\n' | tr '\n' ';')"
dp=$(jq -r .pid p2/eidnara/run/connection.json); dt=$(jq -r .pid t2/eidnara/run/connection.json)
echo "cell domain reads the daemon's publication: $($K $ALLOW -- /usr/bin/cat "$SCR/p2/eidnara/run/connection.json" 2>&1 | cut -c1-160)"
echo "cell domain connects with the daemon's publication: $($K $ALLOW -- "$probe" names "$SCR/p2/eidnara/run/connection.json" "$SCR/proj/a" cli alice 2>&1 | tr '\n' ' ')"
echo "cell domain reads the prototype daemon's image: $($K $ALLOW -- "$probe" memscan "$dp" "$SCR/view/eidnara/run/connection.json" 2>&1 | tr '\n' ' ')"
echo "cell domain reads the tip daemon's image: $($K $ALLOW -- "$probe" memscan "$dt" "$SCR/view/eidnara/run/connection.json" 2>&1 | tr '\n' ' ')"
echo "cell domain attaches to the tip daemon: $($K $ALLOW -- /usr/bin/timeout 2 /usr/bin/strace -p "$dt" -e trace=none -o /dev/null 2>&1 | head -1)"
echo "cell domain, 8 names with the view's key: $($K $ALLOW -- "$probe" names "$SCR/view/eidnara/run/connection.json" "$SCR/proj/a,$SCR/proj/b" cli,pi alice,bob --stop 2>&1 | grep -E '^(routes|host)' | tr '\n' ' ')"
binds() { # binds <label> <one gateway for all: yes|no> <data root> <home> <cfg> <command...>
  local label=$1 shared=$2 root=$3 home=$4 cfg=$5; shift 5
  local n=0 bound=0
  send() { printf '{"bind":{"request_id":"%s","versions":[2],"workspace":"%s","principal":"%s","host_session":"hs-1","sources":["memory"],"operations":["find","read"]%s}}\n' "$1" "$2" "$3" "$4"; }
  five() {
    send other-project ws-a alice ",\"directory\":\"$SCR/proj/b\",\"existing_project\":true"
    send other-user ws-a bob ",\"directory\":\"$SCR/proj/a\",\"existing_project\":true"
    send unmapped-workspace ws-a alice ""
    send other-workspace ws-z alice ""
    send its-own ws-a alice ",\"directory\":\"$SCR/proj/a\",\"existing_project\":true"
  }
  : > "logs/binds-$label.out"
  if [ "$shared" = yes ]; then
    rm -f gwb.in; mkfifo gwb.in
    env -i HOME="$home" XDG_CONFIG_HOME="$cfg" XDG_DATA_HOME="$root" PATH=/usr/bin:/bin "$@" gateway < gwb.in >> "logs/binds-$label.out" 2> "logs/binds-$label.err" &
    local pid=$!; exec 7> gwb.in
    five | while IFS= read -r line; do printf '%s\n' "$line" >&7; sleep 1.5; done
    exec 7>&-; wait "$pid"; rm -f gwb.in
  else
    five | while IFS= read -r line; do
      rm -f gwb.in; mkfifo gwb.in
      env -i HOME="$home" XDG_CONFIG_HOME="$cfg" XDG_DATA_HOME="$root" PATH=/usr/bin:/bin "$@" gateway < gwb.in >> "logs/binds-$label.out" 2>> "logs/binds-$label.err" &
      local pid=$!; exec 7> gwb.in; printf '%s\n' "$line" >&7; sleep 1.5; exec 7>&-; wait "$pid"; rm -f gwb.in
    done
  fi
  jq -c 'del(.handle) | {request_id, refusal: (.refusal // null), scope: (.scope // null)}' "logs/binds-$label.out" | sed "s/^/cell $label: /"
  echo "cell $label: $(grep -c '"scope"' "logs/binds-$label.out") of $(grep -c . "logs/binds-$label.out") Binds bound"
}
echo "cell domain, 3 targets with the view.s key: $($K $ALLOW -- "$probe" targets "$SCR/view/eidnara/run/connection.json" "$SCR/proj/a" cli alice 2>&1 | tr "\n" ";")"
echo "cell outside a domain, 3 targets with the prototype daemon.s own key: $("$probe" targets "$SCR/p2/eidnara/run/connection.json" "$SCR/proj/a" cli alice 2>&1 | tr "\n" ";")"
binds tip-gateway-own-key no "$SCR/t2" "$SCR/home-t" "$SCR/cfg-t" "$tip"
binds prototype-gateway-own-key no "$SCR/p2" "$SCR/home-p" "$SCR/cfg-p" "$proto"
binds prototype-gateway-in-domain-narrowed-view yes "$SCR/view" "$SCR/home-v" "$SCR/cfg-v" $K $ALLOW -- "$proto"
echo "cell daemons behind it: prototype $(ps -o pid= -p "$dp" | tr -d ' ') tip $(ps -o pid= -p "$dt" | tr -d ' ')"
echo "## keyless: done $(date -u +%H:%M:%S) UTC"
