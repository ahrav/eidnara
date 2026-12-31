#!/bin/bash
# gw.sh up <name> <root> <workspace> [principal]: a gateway of the build, bound to one workspace, kept bound.
# gw.sh say <name> <request line>: one request line to it, and the answer it wrote.
# gw.sh find <name> <query>: a Find of that binding, its answer in one line (outcome and count of results).
# gw.sh down <name>: the end of its input, and its exit status and log.
S=/data/tsw/tmp/h389.lhcnPC
cmd=$1; name=$2; G=$S/gw/$name
case $cmd in
  up)
    root=$3; ws=$4; who=${5:-h389-host}
    rm -rf $G; mkdir -p $G; mkfifo $G/in
    setsid nohup $S/rig/gwup.sh $name $root > /dev/null 2>&1 < /dev/null &
    echo "{\"bind\":{\"request_id\":\"bind-$name\",\"versions\":[1],\"workspace\":\"$ws\",\"principal\":\"$who\",\"host_session\":\"s-$name\",\"sources\":[\"memory\"],\"operations\":[\"find\",\"read\"]}}" > $G/in
    for i in $(seq 1 100); do [ -s $G/out ] && break; [ -e $G/status ] && break; sleep 0.1; done
    head -c 400 $G/out; echo; [ -e $G/status ] && echo "ended: $(cat $G/status) $(head -c 300 $G/err)"
    jq -r '.handle // empty' $G/out 2>/dev/null | head -1 > $G/handle
    ;;
  say)
    n0=$(wc -l < $G/out); echo "$3" > $G/in
    for i in $(seq 1 ${WAIT:-80}); do [ "$(wc -l < $G/out)" -gt "$n0" ] && break; [ -e $G/status ] && break; sleep 0.1; done
    tail -n +$((n0+1)) $G/out | cut -c1-${CUT:-600}; [ -e $G/status ] && echo "ended: $(cat $G/status)"
    ;;
  find)
    h=$(cat $G/handle); n0=$(wc -l < $G/out); t0=$(date +%s%N)
    echo "{\"find\":{\"request_id\":\"f-$name-$n0\",\"handle\":\"$h\",\"query\":\"$3\",\"sources\":[\"memory\"],\"limit\":32,\"deadline_ms\":5000}}" > $G/in
    for i in $(seq 1 80); do [ "$(wc -l < $G/out)" -gt "$n0" ] && break; [ -e $G/status ] && break; sleep 0.1; done
    ms=$(( ($(date +%s%N) - t0) / 1000000 ))
    tail -n +$((n0+1)) $G/out | jq -c 'if .refusal then {refusal} else {results: ((.results // []) | length), source: (.sources[0].outcome // null), reason: (.sources[0].reason // null)} end' 2>/dev/null | cut -c1-300 | tr '\n' ' '; echo "(${ms} ms)"; [ -e $G/status ] && echo "ended: $(cat $G/status)"
    ;;
  down)
    kill $(cat $G/holder.pid) 2>/dev/null
    for i in $(seq 1 50); do [ -e $G/status ] && break; sleep 0.1; done
    echo "exit: $(cat $G/status 2>/dev/null || echo still-running)"; tail -n 2 $G/err | cut -c1-300
    ;;
esac
