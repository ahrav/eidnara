# Seat h505's rig: one data root, one configuration directory and one home of its own.
# Usage: . /data/tsw/tmp/h505.0cpSj4/env.sh <build-dir> <root-name>
S=/data/tsw/tmp/h505.0cpSj4
BUILD="$1"
ROOT="$S/$2"
export PATH=/opt/node/line-24/bin:$PATH
mkdir -p "$ROOT" "$ROOT/cfg" "$ROOT/home"
[ -d "$ROOT/data" ] || mkdir -m 700 "$ROOT/data"
host() {
  HOME="$ROOT/home" XDG_CONFIG_HOME="$ROOT/cfg" XDG_DATA_HOME="$ROOT/data" "$BUILD/payload/bin/eidnara-host" "$@"
}
digest_of() {
  head -c -1 "$BUILD/payload-manifest.json" | sha256sum | cut -d ' ' -f 1
}
