# seat h454: the second data root, for the walk from the pinned build of release 1 to the tip
S=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
tip="$S/tip"; pin="$S/build"
export XDG_DATA_HOME="$S/r1" XDG_CONFIG_HOME="$S/cfg1" HOME="$S/home1"
h1() { "$pin/payload/bin/eidnara-host" "$@"; }
host() { "$tip/build/payload/bin/eidnara-host" "$@"; }
