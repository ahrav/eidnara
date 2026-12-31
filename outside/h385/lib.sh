#!/usr/bin/env bash
# Outside seat h385 (explore, system; O2.7): N organizations, a data root and a daemon each.
# Sourced by the run scripts. BUILD names a payload directory (payload/bin/eidnara-host and
# payload-manifest.json), DIGEST its manifest digest, VERS the Bind's versions list.
# Every daemon gets a data root, a configuration directory and a home of its own under the
# seat's scratch directory; the login's own configuration is never read.

host() { # host <orgdir> <args...>
    local o=$1
    shift
    env -i PATH=/usr/bin:/bin XDG_DATA_HOME="$o/data" XDG_CONFIG_HOME="$o/config" HOME="$o/home" \
        "$BUILD/payload/bin/eidnara-host" "$@"
}

mk_org() { # mk_org <orgdir>
    mkdir -p "$1" && mkdir -m 700 "$1/data" "$1/config" "$1/home"
}

now_ms() { echo $(($(date +%s%N) / 1000000)); }

start_org() { # start_org <orgdir>: prints "<ms> <status> <state>"
    local o=$1 t0 t1 st
    t0=$(now_ms)
    host "$o" start --payload-dir "$BUILD" --payload-manifest-digest "$DIGEST" \
        </dev/null >"$o/start.json" 2>"$o/start.err"
    st=$?
    t1=$(now_ms)
    echo "$((t1 - t0)) $st $(jq -r '.state // "none"' "$o/start.json" 2>/dev/null)"
}

stop_org() { host "$1" stop </dev/null >"$1/stop.json" 2>"$1/stop.err"; }

daemon_pid() { jq -r .pid "$1/data/eidnara/run/host-lifecycle.json"; }

# seed <orgdir> <statement>: prints the object id and revision line; sends the statement again while
# the store is starting, as the README says, for at most 60 s.
seed() {
    local o=$1 statement=$2 out end
    end=$(($(now_ms) + 60000))
    while :; do
        out=$(host "$o" gateway --seed "$statement" 2>&1)
        case $out in
        *store_starting*) [ "$(now_ms)" -lt "$end" ] || break; sleep 0.05 ;;
        *) break ;;
        esac
    done
    printf '%s\n' "$out"
}

# proc_row <pid>: rss pss pss_anon pss_file pss_shmem private_clean private_dirty anon_huge threads fds ticks (kB, counts)
proc_row() {
    local p=$1
    awk '/^Rss:/{r=$2} /^Pss:/{p=$2} /^Pss_Anon:/{a=$2} /^Pss_File:/{f=$2} /^Pss_Shmem:/{s=$2}
         /^Private_Clean:/{c=$2} /^Private_Dirty:/{d=$2} /^AnonHugePages:/{h=$2}
         END{printf "%d %d %d %d %d %d %d %d", r, p, a, f, s, c, d, h}' "/proc/$p/smaps_rollup"
    printf ' %d %d %d\n' "$(awk '/^Threads:/{print $2}' "/proc/$p/status")" \
        "$(ls "/proc/$p/fd" | wc -l)" "$(awk '{print $14 + $15}' "/proc/$p/stat")"
}

GW_HELD=()

await_lines() { # await_lines <file> <n> <timeout ms>: 0 once the file holds n lines
    local f=$1 n=$2 end
    end=$(($(now_ms) + $3))
    while [ "$(wc -l <"$f")" -lt "$n" ]; do
        [ "$(now_ms)" -lt "$end" ] || return 1
        sleep 0.01
    done
}

# gw_open <orgdir> <tag> <bind request object>: starts a gateway on a named pipe, sends the Bind, and
# leaves GW_PID, GW_FD, GW_OUT, GW_N and GW_HANDLE for gw_ask and gw_close.
gw_open() {
    local o=$1 tag=$2 bind=$3
    GW_OUT="$o/gw-$tag.out"
    rm -f "$o/gw-$tag.in" "$GW_OUT"
    mkfifo "$o/gw-$tag.in"
    : >"$GW_OUT"
    # The gateway inherits no write end of another gateway's pipe, so each sees the end of its own input.
    (
        for fd in "${GW_HELD[@]}"; do eval "exec $fd>&-"; done
        exec env -i PATH=/usr/bin:/bin XDG_DATA_HOME="$o/data" XDG_CONFIG_HOME="$o/config" HOME="$o/home" \
            "$BUILD/payload/bin/eidnara-host" gateway <"$o/gw-$tag.in" >"$GW_OUT" 2>"$o/gw-$tag.err"
    ) &
    GW_PID=$!
    exec {GW_FD}>"$o/gw-$tag.in"
    GW_HELD+=("$GW_FD")
    GW_N=0
    gw_ask "{\"bind\":$bind}"
    GW_HANDLE=$(sed -n 1p "$GW_OUT" | jq -r '.handle // empty')
}

gw_ask() { # gw_ask <request line, @H@ for the handle>: leaves the answer line in GW_ANSWER (no subshell: GW_N counts here)
    local line=${1//@H@/${GW_HANDLE:-}}
    printf '%s\n' "$line" >&"$GW_FD"
    GW_N=$((GW_N + 1))
    await_lines "$GW_OUT" "$GW_N" 20000 || { GW_ANSWER='{"seat":"no answer within 20 s"}'; return 1; }
    GW_ANSWER=$(sed -n "${GW_N}p" "$GW_OUT")
}

gw_close() { # ends the gateway's input and waits for it; prints its exit status
    exec {GW_FD}>&-
    wait "$GW_PID"
    echo $?
}
