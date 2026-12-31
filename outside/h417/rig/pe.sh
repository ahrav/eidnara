#!/bin/bash
# A person's environment, written out whole (seat h339): pe.sh <home name> <data root name> <peer port> <command...>
# Nothing of the seat's own session reaches the command.
S=/data/tsw/tmp/h417.vJHEAt
home=$1; root=$2; port=$3; shift 3
exec env -i HOME=$S/$home PATH=/opt/node/line-24/bin:$S/install/node_modules/.bin:$S/g/bin:/usr/local/bin:/usr/bin:/bin TERM=xterm-256color LANG=C.UTF-8 TMPDIR=$S/t XDG_DATA_HOME=$S/d/$root AWS_ACCESS_KEY_ID=AKIDH339SCRIPTEDONLY AWS_SECRET_ACCESS_KEY=h339/scripted+only/secret AWS_REGION=us-east-1 HTTPS_PROXY=http://127.0.0.1:$port NODE_EXTRA_CA_CERTS=$S/peer-0/cert.pem "$@"
