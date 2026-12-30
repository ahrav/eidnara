# environment of every product process this seat starts: its own data root, home and configuration directory.
# HOSTBIN is the launcher of the payload that the README's install steps built from commit 45d36df0f (release profile).
S=/data/tsw/tmp/h360.eVDwVg
HOSTBIN=${HOSTBIN:-/data/tsw/checkout/packages/host-linux-x64-gnu/payload/bin/eidnara-host}
ROOT=${ROOT:-$S/d2}
host() { env -i PATH=/usr/bin:/bin HOME=$S/home XDG_CONFIG_HOME=$S/cfg XDG_DATA_HOME=$ROOT "$HOSTBIN" "$@"; }
