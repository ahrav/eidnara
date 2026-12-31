#!/bin/bash
# The tip's own `eidnara-host` over a development payload, as the daemon crate's lane `portable_build` starts it, with a
# home, a configuration directory and a data root of the walk's own.
t=/data/tsw/tmp/h412.3Lvk/t
exec env -i PATH=/usr/bin:/bin HOME="$t/home" XDG_CONFIG_HOME="$t/config" XDG_DATA_HOME="$t/data" EIDNARA_HOST_TEST_PHASE_CAP_MS=30000 EIDNARA_HOST_TEST_ALLOW_SELF_EXEC=1 /data/tsw/checkout/target/debug/eidnara-host "$@"
