#!/usr/bin/env bash
# Outside seat h385: a system-call census of one organization's life (the host command's start, the daemon, one
# seeding statement, one gateway with a Bind, a Find and a Read, a mapped Bind, and the host command's stop), for
# two organizations with equal names and a data root each. The report lists every path, socket address and
# shared-memory name outside the organization's own directory that its processes name in a system call.
# Usage: census.sh <pin|tip> <rundir>
set -u
here=$(cd "$(dirname "$0")" && pwd)
. "$here/lib.sh"
S=$(cat "$HOME/research/outside/scratch-path.txt")
tag=$1 run=$2
case $tag in
pin) BUILD=$S/pin/build VERS='[1]' ;;
tip) BUILD=$S/tip/build VERS='[2,1]' ;;
proto) BUILD=$S/proto/build VERS='[2,1]' ;;
*) echo "unknown build $tag" >&2; exit 2 ;;
esac
DIGEST=$(head -c -1 "$BUILD/payload-manifest.json" | sha256sum | cut -d ' ' -f 1)
mkdir -p "$S/project/.git" "$S/project/src" && mkdir "$run" || exit 2
proj=$S/project/src
calls='trace=%file,%network,%ipc,memfd_create,mq_open,inotify_add_watch,fanotify_mark,io_uring_setup,flock'
traced() { # traced <orgdir> <name> <args...>: the host command under strace, its children followed
    local o=$1 name=$2
    shift 2
    strace -f -qq -s 300 -e "$calls" -o "$o/trace-$name.txt" \
        env -i PATH=/usr/bin:/bin XDG_DATA_HOME="$o/data" XDG_CONFIG_HOME="$o/config" HOME="$o/home" \
        "$BUILD/payload/bin/eidnara-host" "$@"
}
memory='{"category":"FACT","summary":"the harbor opens at six","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}'
bind="{\"bind\":{\"request_id\":\"b\",\"versions\":$VERS,\"workspace\":\"ws\",\"principal\":\"alice\",\"host_session\":\"s-1\",\"sources\":[\"memory\"],\"operations\":[\"find\",\"read\"]}}"
mapped="{\"bind\":{\"request_id\":\"b\",\"versions\":$VERS,\"workspace\":\"ws\",\"principal\":\"alice\",\"host_session\":\"s-1\",\"sources\":[\"memory\"],\"operations\":[\"find\",\"read\"],\"directory\":\"$proj\",\"existing_project\":true}}"
for i in 1 2; do
    o=$run/o$i
    mk_org "$o"
    # The start's strace follows the daemon until the stop below ends it.
    traced "$o" start start --payload-dir "$BUILD" --payload-manifest-digest "$DIGEST" </dev/null >"$o/start.json" 2>"$o/start.err" &
    tracer=$!
    for _ in $(seq 1 200); do [ -s "$o/start.json" ] && break; sleep 0.05; done
    touch "$o/data/eidnara/portable-seeding.marker"
    sleep 1
    traced "$o" seed gateway --seed "{\"workspace\":\"ws\",\"existing_project\":false,\"write\":{\"put\":{\"name\":\"note\",\"memory\":$memory}}}" >"$o/seed.out" 2>&1
    key=$(jq -r .object_id "$o/seed.out")
    printf '%s\n%s\n%s\n' "$bind" \
        "{\"find\":{\"request_id\":\"f\",\"handle\":\"@H@\",\"query\":\"harbor\",\"sources\":[\"memory\"],\"limit\":8,\"deadline_ms\":5000}}" \
        "{\"read\":{\"request_id\":\"r\",\"handle\":\"@H@\",\"source\":\"memory\",\"key\":\"$key\",\"revision\":1,\"deadline_ms\":5000}}" >"$o/lines.txt"
    # One gateway under strace on a named pipe: the handle of its Bind goes into the two lines behind it.
    mkfifo "$o/in"
    traced "$o" gateway gateway <"$o/in" >"$o/gw.out" 2>"$o/gw.err" &
    gw=$!
    exec {w}>"$o/in"
    sed -n 1p "$o/lines.txt" >&"$w"
    await_lines "$o/gw.out" 1 20000
    handle=$(sed -n 1p "$o/gw.out" | jq -r .handle)
    sed -n 2p "$o/lines.txt" | sed "s/@H@/$handle/" >&"$w"
    await_lines "$o/gw.out" 2 20000
    sed -n 3p "$o/lines.txt" | sed "s/@H@/$handle/" >&"$w"
    await_lines "$o/gw.out" 3 20000
    exec {w}>&-
    wait "$gw"
    printf '%s\n' "$mapped" | traced "$o" mapped gateway >"$o/gw-mapped.out" 2>"$o/gw-mapped.err"
    traced "$o" status status >"$o/status.json" 2>"$o/status.err"
    traced "$o" stop stop </dev/null >"$o/stop.json" 2>"$o/stop.err"
    wait "$tracer"
    echo "org$i: start $(jq -r .state "$o/start.json"), seed $(cat "$o/seed.out"), answers $(wc -l <"$o/gw.out"), mapped $(jq -r '.handle // .refusal' "$o/gw-mapped.out" | cut -c1-12), stop $(jq -r .state "$o/stop.json")"
done
