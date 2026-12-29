#!/bin/bash
# start-lab.sh [ROOT]: starts the lab from the tree's e2e package, with Node 24 first on the PATH and the harness's
# temporary directories inside the seat's scratch.
S=/data/tsw/tmp/h227.VVhLF8
export PATH=/opt/node/line-24/bin:$PATH
export TMPDIR=$S/t
export H227_ROOT=${1:-r1}
export EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN=/data/tsw/checkout/target/release/examples/direct_host_fixture
cd /data/tsw/checkout/packages/e2e-tests && nohup bun "$S/lab/lab.ts" > "$S/lab/lab.log" 2>&1 &
echo $! > "$S/lab/lab.pid"
