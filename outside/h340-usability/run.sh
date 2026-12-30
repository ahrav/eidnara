#!/bin/bash
# Runs one case of seat h340 against the daemon of one data root.
# usage: run.sh <data-root-name> <case-name>   (reads cases/<case>.jsonl, writes cases/<case>.out)
# The scratch directory holds the data roots (d1, d2, ...), a `home` and a `cfg` directory; the binary is built from
# `smallhost/` with `CARGO_TARGET_DIR=<checkout>/target cargo build --release`.
D=${H340_SCRATCH:-/data/tsw/tmp/h340.hfCemq}
SMALLHOST=${H340_SMALLHOST:-/data/tsw/checkout/target/release/smallhost}
env -i PATH=/usr/bin:/bin HOME=$D/home XDG_CONFIG_HOME=$D/cfg "$SMALLHOST" "$D/$1" < "$D/cases/$2.jsonl" > "$D/cases/$2.out" 2> "$D/cases/$2.err"
echo "rc=$?"
