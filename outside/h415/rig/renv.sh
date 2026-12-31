#!/bin/bash
# Clean environment of the OpenCode user "O". Usage: oenv.sh [VAR=VALUE ...] command args
S=/data/tsw/tmp/h415.82gIwn; P=${H415_P:-r}
exec env -i \
  PATH=$S/inst/node_modules/.bin:/opt/node/line-24/bin:/home/tsw/.local/bin:/usr/local/bin:/usr/bin:/bin \
  HOME=$S/$P/h XDG_CONFIG_HOME=$S/$P/c XDG_DATA_HOME=$S/$P/d XDG_CACHE_HOME=$S/$P/k TMPDIR=$S/$P/t \
  AWS_ACCESS_KEY_ID=AKIDBEDROCKONLYE2E AWS_SECRET_ACCESS_KEY=bedrock/only+e2e/secret AWS_SESSION_TOKEN=bedrock-only-e2e-session-token AWS_REGION=us-east-1 \
  HTTPS_PROXY=$(cat $S/rig/front.proxy 2>/dev/null) NODE_EXTRA_CA_CERTS=$S/rig/tls/cert.pem \
  npm_config_audit=false TERM=xterm-256color LANG=C.UTF-8 "$@"
