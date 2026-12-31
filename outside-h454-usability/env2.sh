# seat h454: the third data root, for the walk from the newest release tag (eidnara-2026.12.29, 64398ec5ba) to the tip
S=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
tip="$S/tip"; rel="$S/rel"
export XDG_DATA_HOME="$S/r2" XDG_CONFIG_HOME="$S/cfg2" HOME="$S/home2"
hr() { "$rel/build/payload/bin/eidnara-host" "$@"; }
host() { "$tip/build/payload/bin/eidnara-host" "$@"; }
