# seat h458: the environment of the prototype build (the position in `workspace show`), debug profile, on the data root of ROOT
S=/data/tsw/tmp/h458.eGXHmV
proto="$S/proto"
export XDG_DATA_HOME="$S/${ROOT:-k}" XDG_CONFIG_HOME="$S/cfg" HOME="$S/home"
hostp() { "$proto/build/payload/bin/eidnara-host" "$@"; }
pos() { "$S/store_position" "$@"; }
