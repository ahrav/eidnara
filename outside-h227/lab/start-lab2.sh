#!/bin/bash
# start-lab2.sh: the second lab (data root r2, production search route), beside the first.
S=/data/tsw/tmp/h227.VVhLF8
export PATH=/opt/node/line-24/bin:$PATH
export TMPDIR=$S/t
export H227_ROOT=r2
export H227_LAB=$S/lab2
export EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN=/data/tsw/checkout/target/release/examples/direct_host_fixture
cd /data/tsw/checkout/packages/e2e-tests && nohup bun "$S/lab/lab-any.ts" > "$S/lab2/lab.log" 2>&1 &
echo $! > "$S/lab2/lab.pid"
