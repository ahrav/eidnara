# h292 scratch environment: two data roots, one for each organization, each with a home and a configuration directory of its own.
S=/data/tsw/tmp/h292.ICUZy0
PAY=/data/tsw/checkout/packages/host-linux-x64-gnu
HOSTBIN=$PAY/payload/bin/eidnara-host
hostA() { env -i PATH=/usr/bin:/bin HOME="$S/hA" XDG_CONFIG_HOME="$S/cA" XDG_DATA_HOME="$S/A" "$HOSTBIN" "$@"; }
hostZ() { env -i PATH=/usr/bin:/bin HOME="$S/hZ" XDG_CONFIG_HOME="$S/cZ" XDG_DATA_HOME="$S/Z" "$HOSTBIN" "$@"; }
hostB() { env -i PATH=/usr/bin:/bin HOME="$S/hB" XDG_CONFIG_HOME="$S/cB" XDG_DATA_HOME="$S/B" "$HOSTBIN" "$@"; }
hostC() { env -i PATH=/usr/bin:/bin HOME="$S/hC" XDG_CONFIG_HOME="$S/cC" XDG_DATA_HOME="$S/C" "$HOSTBIN" "$@"; }
hostD() { env -i PATH=/usr/bin:/bin HOME="$S/hD" XDG_CONFIG_HOME="$S/cD" XDG_DATA_HOME="$S/D" "$HOSTBIN" "$@"; }
