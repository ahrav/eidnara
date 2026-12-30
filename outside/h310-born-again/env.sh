# Sourced by every script here. H310_SCR names a scratch directory of the caller's own (at most 60 bytes, so that a data
# root below it stays within the 84 bytes the product takes); H310_REPO the checkout whose build is under test.
# Descends from `outside/h287-frame/env.sh` of seat h287 (and h265's before it).
: "${H310_SCR:?set H310_SCR to a scratch directory of your own, at most 60 bytes}"
export SCR="$H310_SCR"
export TOOLS="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
export H310_REPO="${H310_REPO:?set H310_REPO to the checkout under test}"
export H287_REPO="$H310_REPO" H287_SCR="$SCR"
export PATH=/opt/node/line-24/bin:$PATH
export BUILD="${H310_BUILD:-$SCR/build}"
export EHOST="${EHOST:-$BUILD/payload/bin/eidnara-host}"
export DIGEST="$(head -c -1 "$BUILD/payload-manifest.json" | sha256sum | cut -d ' ' -f 1)"
export H310_HOME="${H310_HOME:-$SCR/home}"
# host <root> <args...>: the launcher under the data root $SCR/<root>, with a home and a configuration directory of the
# test's own, so that the login's configuration is neither read nor written.
host() { local root="$1"; shift; HOME="$H310_HOME" XDG_CONFIG_HOME="$H310_HOME/.config" XDG_DATA_HOME="$SCR/$root" "$EHOST" "$@"; }
hstart() { host "$1" start --payload-dir "$BUILD" --payload-manifest-digest "$DIGEST" < /dev/null > /dev/null 2>&1; }
hstop() { host "$1" stop > /dev/null 2>&1; }
# gw <root> <bind json> <requests file>: one bound gateway under the data root.
gw() { local root="$1"; shift; HOME="$H310_HOME" XDG_CONFIG_HOME="$H310_HOME/.config" XDG_DATA_HOME="$SCR/$root" bun "$TOOLS/gw.ts" "$EHOST" "$@"; }
# seed <root> <statement json>: one seeding statement; prints stdout, and the refusal's words where it prints none.
seed() { local root="$1" out; touch "$SCR/$root/eidnara/portable-seeding.marker"; out="$(host "$root" gateway --seed "$2" 2>&1)"; printf '%s\n' "$out"; }
# pi <root> <dir> <work> <session> <steps file>: one scripted Pi session with the product's own extension in process.
pi_day() { local root="$1" dir="$2" work="$3" session="$4" steps="$5"; mkdir -p "$work"; (cd "$H310_REPO" && HOME="$H310_HOME" XDG_DATA_HOME="$work/pi-data" timeout 300 bun "$TOOLS/piday.ts" "$SCR/$root/eidnara/run/connection.json" "$dir" "$work" "$session" "$steps" 2>>"$work/$session.err"); }
# wire <root> <dir> <harness> <session> <body json>: one request of a plugin's kind over a context route.
wire() { local root="$1" dir="$2" harness="$3" session="$4" body="$5"; (cd "$H310_REPO" && HOME="$H310_HOME" bun "$TOOLS/wire.ts" "$SCR/$root/eidnara/run/connection.json" "$dir" "$harness" "$session" "$body" 2>&1); }
