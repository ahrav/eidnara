#!/bin/bash
# start-lab6.sh: a third lab (data root r5, production search route), for the kill trials beside a current projection.
S=/data/tsw/tmp/h227.VVhLF8
export PATH=/opt/node/line-24/bin:$PATH
export TMPDIR=$S/t
export H227_ROOT=r10
export H227_LAB=$S/lab6
export EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN=/data/tsw/tmp/h227.VVhLF8/proto-target/release/examples/direct_host_fixture
cd /data/tsw/checkout/packages/e2e-tests && nohup bun "$S/lab/lab-any.ts" > "$S/lab6/lab.log" 2>&1 &
echo $! > "$S/lab6/lab.pid"
