#!/bin/bash
# The README's `host` function for the pinned build of release 1, with a home and a configuration directory of the walk's own.
contract=/data/tsw/tmp/h412.3Lvk/c
exec env -i PATH=/usr/bin:/bin HOME="$contract/home" XDG_CONFIG_HOME="$contract/config" XDG_DATA_HOME="$contract/data" "$contract/build/payload/bin/eidnara-host" "$@"
