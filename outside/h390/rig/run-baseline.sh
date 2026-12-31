#!/bin/bash
# Outside seat h390: the repository's own paraphrase test, unchanged, as the baseline of the plugin's two roads.
export PATH=/opt/node/line-24/bin:$PATH
export EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN=/data/tsw/checkout/target/debug/examples/direct_host_fixture
export EIDNARA_E2E_PAYLOAD_DIR=/data/tsw/checkout/packages/host-linux-x64-gnu
export EIDNARA_E2E_SEARCH_ADMISSION_RECORDS_BIN=/data/tsw/checkout/target/debug/examples/search_admission_records
export EIDNARA_SHM_NATIVE_CLAIMED_TARGET=1
cd /data/tsw/checkout/packages/e2e-tests || exit 1
date -u +%H:%M:%SZ
bun test tests/fixture-production-search.test.ts --timeout 1500000
echo "exit=$?"
date -u +%H:%M:%SZ
