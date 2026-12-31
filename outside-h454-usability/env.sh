# environment of every command of seat h454: a data root, a configuration home and a home of its own
S=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
tip="$S/tip"
export XDG_DATA_HOME="$S/d" XDG_CONFIG_HOME="$S/cfg" HOME="$S/home"
host() { "$tip/build/payload/bin/eidnara-host" "$@"; }
