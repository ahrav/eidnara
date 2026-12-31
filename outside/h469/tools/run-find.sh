#!/bin/bash
# run-find.sh LABEL KIND STAGES [VERSION]: one run of the h469 table for one kind, its lines kept under runs/.
S=/data/tsw/tmp/h469.GnF4qA
cd /data/tsw/checkout || exit 1
label=$1; kind=$2; stages=$3; version=${4:-1}
EIDNARA_DIRECT_HOST_FIXTURE_BIN=/data/tsw/checkout/target/release/examples/direct_host_fixture \
  H469_KIND=$kind H469_STAGES=$stages H469_VERSION=$version \
  cargo test --release --locked -p daemon --test portable_gateway h469_dead_rows_table -- --ignored --nocapture \
  > $S/runs/$label.log 2>&1
echo "exit=$?" >> $S/runs/$label.log
