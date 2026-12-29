#!/bin/bash
# The person's shell for a hand cell: pe.sh <cell> <install> <lane port> <command...>
S=/data/tsw/tmp/h288.RugW
cell=$1; install=$2; port=$3; shift 3
lane=$(grep -l "proxy http://127.0.0.1:$port " $S/peer-*/ready | head -1 | sed 's|.*/peer-\(.\)/ready|\1|')
# the caller's directory is the person's directory
exec env -i HOME=$S/hl-$cell PATH=/opt/node/line-24/bin:$S/$install/node_modules/.bin:$S/h/g/bin:/usr/local/bin:/usr/bin:/bin TERM=xterm-256color LANG=C.UTF-8 TMPDIR=$S/t/$lane XDG_DATA_HOME=$S/d/$cell AWS_ACCESS_KEY_ID=AKIDH288OTHERKEYONLY AWS_SECRET_ACCESS_KEY=h288/scripted+only/secret AWS_REGION=us-east-1 HTTPS_PROXY=http://127.0.0.1:$port NODE_EXTRA_CA_CERTS=$S/peer-$lane/cert.pem "$@"
