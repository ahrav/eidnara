#!/bin/bash
# The person's shell of seat h300: pe.sh <cell> <command...>; home hl-<cell>, data root d/<cell>, the install of the tip.
S=/data/tsw/tmp/h300.w8J3W5
cell=$1; shift
exec env -i HOME=$S/hl-$cell PATH=/opt/node/line-24/bin:$S/i-tip/node_modules/.bin:$S/bin:/usr/local/bin:/usr/bin:/bin TERM=xterm-256color LANG=C.UTF-8 TMPDIR=$S/t/a XDG_DATA_HOME=$S/d/$cell AWS_ACCESS_KEY_ID=AKIDH300SCRIPTEDONLY AWS_SECRET_ACCESS_KEY=h300/scripted+only/secret AWS_REGION=us-east-1 HTTPS_PROXY=http://127.0.0.1:18300 NODE_EXTRA_CA_CERTS=$S/peer-a/cert.pem "$@"
