# Sourced by every script here. H320_SCR names a scratch directory of the caller's own (at most 60 bytes, so that a data
# root below it stays within the 84 bytes the product takes); H320_REPO the checkout whose build is under test.
# Descends from `outside/h310-born-again/env.sh` of seat h310 (and h287's and h265's before it); the TypeScript
# drivers keep their `H287_*` variables, which this file sets.
: "${H320_SCR:?set H320_SCR to a scratch directory of your own, at most 60 bytes}"
export SCR="$H320_SCR"
export TOOLS="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
export H320_REPO="${H320_REPO:?set H320_REPO to the checkout under test}"
export H287_REPO="$H320_REPO" H287_SCR="$SCR"
export PATH=/opt/node/line-24/bin:$PATH
export BUILD="${H320_BUILD:-$SCR/build}"
export EHOST="${EHOST:-$BUILD/payload/bin/eidnara-host}"
export DIGEST="$(head -c -1 "$BUILD/payload-manifest.json" | sha256sum | cut -d ' ' -f 1)"
export H320_HOME="${H320_HOME:-$SCR/home}"
# host <root> <args...>: the launcher under the data root $SCR/<root>, with a home and a configuration directory of the
# test's own, so that the login's configuration is neither read nor written.
host() { local root="$1"; shift; HOME="$H320_HOME" XDG_CONFIG_HOME="$H320_HOME/.config" XDG_DATA_HOME="$SCR/$root" "$EHOST" "$@"; }
hstart() { host "$1" start --payload-dir "$BUILD" --payload-manifest-digest "$DIGEST" < /dev/null > /dev/null 2>&1; }
hstop() { host "$1" stop > /dev/null 2>&1; }
# gw <root> <bind json> <requests file>: one bound gateway under the data root.
gw() { local root="$1"; shift; HOME="$H320_HOME" XDG_CONFIG_HOME="$H320_HOME/.config" XDG_DATA_HOME="$SCR/$root" bun "$TOOLS/gw.ts" "$EHOST" "$@"; }
# tools <root> <bind json with request_id> <queries.json>: the questions through the gateway's tool mode.
tools() { local root="$1"; shift; HOME="$H320_HOME" XDG_CONFIG_HOME="$H320_HOME/.config" XDG_DATA_HOME="$SCR/$root" bun "$TOOLS/tools.ts" "$EHOST" "$1" "$2" /dev/null; }
# seed <root> <statement json>: one seeding statement; prints stdout, and the refusal's words where it prints none.
seed() { local root="$1" out; touch "$SCR/$root/eidnara/portable-seeding.marker"; out="$(host "$root" gateway --seed "$2" 2>&1)"; printf '%s\n' "$out"; }
# pi_day <root> <dir> <work> <session> <steps file>: one scripted Pi session with the product's own extension in
# process. The twin's own home is $work/home; H320_PRINCIPAL names the user in its configuration, where set.
pi_day() { local root="$1" dir="$2" work="$3" session="$4" steps="$5"; mkdir -p "$work/home"; (cd "$H320_REPO" && HOME="$work/home" XDG_DATA_HOME="$work/pi-data" timeout "${H320_PI_TIMEOUT:-600}" ${H320_PI_WRAP:-} bun "$TOOLS/piday.ts" "$SCR/$root/eidnara/run/connection.json" "$dir" "$work" "$session" "$steps" 2>>"$work/$session.err"); }
# wire <root> <dir> <harness> <session> <body json> [principal]: one request of a plugin's kind over a context route.
wire() { local root="$1" dir="$2" harness="$3" session="$4" body="$5" principal="${6:-}"; (cd "$H320_REPO" && HOME="$H320_HOME" bun "$TOOLS/wire.ts" "$SCR/$root/eidnara/run/connection.json" "$dir" "$harness" "$session" "$body" $principal 2>&1); }
# waitfile <path> [seconds]: wait until a file stands, at most the given seconds (120).
waitfile() { local n=0 max="${2:-120}"; while [ ! -e "$1" ]; do sleep 0.2; n=$((n + 1)); [ "$n" -ge $((max * 5)) ] && return 1; done; return 0; }
# The system calls that name a place: every call with a path, and the calls that bind, connect, lock or name memory.
export H320_TRACE='%file,bind,connect,flock,memfd_create'
# hstart_traced <root> <trace file>: the daemon started under `strace -f`, which stays with it until it ends.
hstart_traced() { local root="$1" file="$2"; HOME="$H320_HOME" XDG_CONFIG_HOME="$H320_HOME/.config" XDG_DATA_HOME="$SCR/$root" strace -f -qq -y -s 256 -o "$file" -e trace="$H320_TRACE" "$EHOST" start --payload-dir "$BUILD" --payload-manifest-digest "$DIGEST" < /dev/null > /dev/null 2>&1 & }
