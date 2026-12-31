# seat h458: the environment of the release build's daemon: a data root of its own ($S/kr)
S=/data/tsw/tmp/h458.eGXHmV
rel="$S/rel"
export XDG_DATA_HOME="$S/${ROOT:-kr}" XDG_CONFIG_HOME="$S/cfgr" HOME="$S/homer"
hostr() { "$rel/build/payload/bin/eidnara-host" "$@"; }
