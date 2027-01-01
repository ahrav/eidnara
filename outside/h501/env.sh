# Scratch environment of seat h501. Source it in each shell.
S=/data/tsw/tmp/h501.VQAItW
export PATH=/opt/node/line-24/bin:$PATH
# rel: the newest release's build (eidnara-2026.12.29), data root r1
relhost() { env -i PATH="$PATH" HOME="$S/home1" XDG_CONFIG_HOME="$S/cfg1" XDG_DATA_HOME="$S/r1" "$S/release/unpacked/package/payload/bin/eidnara-host" "$@"; }
# tip: the build of origin/main afc17cd30a, data root r2
tiphost() { env -i PATH="$PATH" HOME="$S/home2" XDG_CONFIG_HOME="$S/cfg2" XDG_DATA_HOME="$S/r2" "$S/tip/package/payload/bin/eidnara-host" "$@"; }
# tip, second data root r4 with its own configuration directory cfg4 (the capture switch's runs)
tip4host() { env -i PATH="$PATH" HOME="$S/home4" XDG_CONFIG_HOME="$S/cfg4" XDG_DATA_HOME="$S/r4" "$S/tip/package/payload/bin/eidnara-host" "$@"; }
