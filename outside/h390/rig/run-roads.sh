#!/bin/bash
# Outside seat h390: the rig of the three roads. $1 names the run; the report goes to the research directory.
export PATH=/opt/node/line-24/bin:$PATH
export EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN=/data/tsw/checkout/target/debug/examples/direct_host_fixture
export EIDNARA_E2E_PAYLOAD_DIR=${H390_PAYLOAD:-/data/tsw/checkout/packages/host-linux-x64-gnu}
export EIDNARA_E2E_SEARCH_ADMISSION_RECORDS_BIN=/data/tsw/checkout/target/debug/examples/search_admission_records
export EIDNARA_SHM_NATIVE_CLAIMED_TARGET=1
export H390_OUT=/home/tsw/research/outside/h390/records/roads-$1.json
cd /data/tsw/checkout/packages/e2e-tests || exit 1
date -u +%H:%M:%SZ
git -C /data/tsw/checkout rev-parse HEAD
bun test ../../outside/h390/rig/${H390_RIG:-retrieval-roads}.test.ts --timeout 1500000
echo "exit=$?"
date -u +%H:%M:%SZ
