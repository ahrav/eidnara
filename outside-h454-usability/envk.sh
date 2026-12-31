# seat h454: the fourth data root, for the rows on a store that is replaced or put back
S=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
tip="$S/tip"
export XDG_DATA_HOME="$S/k" XDG_CONFIG_HOME="$S/cfgk" HOME="$S/homek"
host() { "$tip/build/payload/bin/eidnara-host" "$@"; }
