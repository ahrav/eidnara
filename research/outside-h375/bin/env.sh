# Seat h375: the environment of every product process of the walk. Sourced by each shell line.
# The paths are the seat's scratch directory, written out as they were run.
S=/data/tsw/tmp/h375.Hpt5ex
contract=$S/contract
export PATH=/opt/node/line-24/bin:$PATH
# The README's own function, with a home and a configuration directory of the seat's own beside the data root.
host() { HOME="$S/home" XDG_CONFIG_HOME="$S/home/.config" XDG_DATA_HOME="$contract/data" "$contract/build/payload/bin/eidnara-host" "$@"; }
# The same for any program that the README starts with XDG_DATA_HOME alone (the reference client, the example).
pinned() { HOME="$S/home" XDG_CONFIG_HOME="$S/home/.config" XDG_DATA_HOME="$contract/data" "$@"; }
