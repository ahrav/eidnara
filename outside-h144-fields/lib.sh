# Shared setup of the h144 runs: one data root, one configuration home, one build.
# Source it with ROOT (a data root of at most 84 bytes) and BUILD (a payload directory) set.
: "${ROOT:?set ROOT to the data root}"
: "${BUILD:?set BUILD to the payload directory}"
BIN="$BUILD/payload/bin/eidnara-host"
CFG="${CFG:-$ROOT.cfg}"
HOMEDIR="${HOMEDIR:-$ROOT.home}"
mkdir -p "$CFG" "$HOMEDIR"
[ -d "$ROOT" ] || mkdir -m 700 "$ROOT"

# Every process of the product runs under the scratch data root, configuration home and home directory.
host() {
    env XDG_DATA_HOME="$ROOT" XDG_CONFIG_HOME="$CFG" HOME="$HOMEDIR" "$BIN" "$@"
}

host_start() {
    host start --payload-dir "$BUILD" --payload-manifest-digest "$(cat "$BUILD/digest.txt")" < /dev/null
}

# seed <statement-json>: prints the seeding line; sends again while the store is starting.
seed() {
    local out tries=0
    while :; do
        out=$(host gateway --seed "$1" 2>&1)
        case "$out" in
            *store_starting*) tries=$((tries + 1)); [ "$tries" -lt 200 ] || { echo "$out"; return 1; }; sleep 0.1 ;;
            *) echo "$out"; return 0 ;;
        esac
    done
}

put() { # put <workspace> <name> <summary>
    seed "{\"workspace\":\"$1\",\"existing_project\":false,\"write\":{\"put\":{\"name\":\"$2\",\"memory\":{\"category\":\"FACT\",\"summary\":\"$3\",\"rationale\":\"\",\"source_kind\":\"assistant\",\"lineage\":\"eidnara_memory\"}}}}"
}

correct() { # correct <workspace> <object_id> <revision> <summary>
    seed "{\"workspace\":\"$1\",\"existing_project\":false,\"write\":{\"correct\":{\"predecessor\":{\"object_id\":\"$2\",\"revision\":$3},\"memory\":{\"category\":\"FACT\",\"summary\":\"$4\",\"rationale\":\"\",\"source_kind\":\"assistant\",\"lineage\":\"eidnara_memory\"}}}}"
}

# One gateway as a coprocess: gw_open <workspace>, gw_ask <line> (prints the answer line), gw_close.
gw_open() {
    # GWBIN names another build's binary for the gateway alone, beside the daemon of BUILD.
    coproc GW { env XDG_DATA_HOME="$ROOT" XDG_CONFIG_HOME="$CFG" HOME="$HOMEDIR" "${GWBIN:-$BIN}" gateway 2>>"${GWLOG:-/dev/null}"; }
    GW_IN=${GW[1]} GW_OUT=${GW[0]} GW_CHILD=$GW_PID
    local bound
    bound=$(gw_ask "{\"bind\":{\"request_id\":\"b\",\"versions\":[1],\"workspace\":\"$1\",\"principal\":\"p-1\",\"host_session\":\"s-1\",\"sources\":[\"memory\"],\"operations\":[\"find\",\"read\"]}}")
    HANDLE=$(printf '%s' "$bound" | jq -r '.handle // empty')
    [ -n "$HANDLE" ] || { echo "bind failed: $bound" >&2; return 1; }
}

gw_ask() {
    printf '%s\n' "$1" >&"$GW_IN"
    local line
    IFS= read -r -u "$GW_OUT" line
    printf '%s\n' "$line"
}

gw_find() { # gw_find <query> [limit]
    gw_ask "{\"find\":{\"request_id\":\"f\",\"handle\":\"$HANDLE\",\"query\":\"$1\",\"sources\":[\"memory\"],\"limit\":${2:-8},\"deadline_ms\":5000}}"
}

gw_read() { # gw_read <key> <revision>
    gw_ask "{\"read\":{\"request_id\":\"r\",\"handle\":\"$HANDLE\",\"source\":\"memory\",\"key\":\"$1\",\"revision\":$2,\"deadline_ms\":5000}}"
}

gw_close() {
    eval "exec $GW_IN>&-"
    wait "$GW_CHILD" 2>/dev/null
}
