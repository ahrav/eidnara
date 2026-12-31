# seat h458: the environment of every command: a data root, a configuration home and a home of its own
S=/data/tsw/tmp/h458.eGXHmV
tip="$S/tip"
export XDG_DATA_HOME="$S/${ROOT:-k}" XDG_CONFIG_HOME="$S/cfg" HOME="$S/home"
host() { "$tip/build/payload/bin/eidnara-host" "$@"; }
pos() { "$S/store_position" "$@"; }
