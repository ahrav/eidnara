#!/bin/bash
# start-lab5.sh: a third lab (data root r5, production search route), for the kill trials beside a current projection.
S=/data/tsw/tmp/h227.VVhLF8
export PATH=/opt/node/line-24/bin:$PATH
export TMPDIR=$S/t
export H227_ROOT=r5
export H227_LAB=$S/lab5
export EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN=/data/tsw/checkout/target/release/examples/direct_host_fixture
cd /data/tsw/checkout/packages/e2e-tests && nohup bun "$S/lab/lab-any.ts" > "$S/lab5/lab.log" 2>&1 &
echo $! > "$S/lab5/lab.pid"
