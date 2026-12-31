#!/bin/bash
# Clean environment of the Pi user "P". Usage: penv.sh [VAR=VALUE ...] command args
S=/data/tsw/tmp/h415.82gIwn; P=${H415_P:-q}
PEER=$(cat $S/rig/peer.h2 2>/dev/null)
exec env -i \
  PATH=$S/inst/node_modules/.bin:/opt/node/line-24/bin:/home/tsw/.pi/agent/install/releases/1.10.0/node_modules/.bin:/usr/local/bin:/usr/bin:/bin \
  HOME=$S/$P/h XDG_CONFIG_HOME=$S/$P/c XDG_DATA_HOME=$S/$P/d XDG_CACHE_HOME=$S/$P/k TMPDIR=$S/$P/t \
  PI_CODING_AGENT_DIR=$S/$P/h/.pi/agent PI_OFFLINE=1 PI_SKIP_VERSION_CHECK=1 \
  AWS_ACCESS_KEY_ID=AKIDBEDROCKONLYE2E AWS_SECRET_ACCESS_KEY=bedrock/only+e2e/secret AWS_SESSION_TOKEN=bedrock-only-e2e-session-token AWS_REGION=us-east-1 \
  AWS_ENDPOINT_URL_BEDROCK_RUNTIME=$PEER \
  TERM=xterm-256color LANG=C.UTF-8 "$@"
