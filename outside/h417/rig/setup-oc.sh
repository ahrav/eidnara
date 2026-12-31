#!/bin/bash
# Seat h417: the README's setup of OpenCode in the base home (after seat h339's setup-home.sh, its OpenCode line).
S=/data/tsw/tmp/h417.vJHEAt
home=$S/hb
export HOME=$home PATH=/opt/node/line-24/bin:$S/install/node_modules/.bin:$S/g/bin:/usr/local/bin:/usr/bin:/bin TERM=xterm-256color LANG=C.UTF-8 TMPDIR=$S/t
export XDG_DATA_HOME=$S/d/setup
export AWS_ACCESS_KEY_ID=AKIDH339SCRIPTEDONLY AWS_SECRET_ACCESS_KEY=h339/scripted+only/secret AWS_REGION=us-east-1 HTTPS_PROXY=http://127.0.0.1:18417 NODE_EXTRA_CA_CERTS=$S/peer-0/cert.pem
cd "$S/install" || exit 9
/usr/bin/bun $S/rig/tty.ts 90000 $S/rig/steps-oc3.json -- eidnara setup --harness opencode 2>&1 | tail -12
cat "$home/.config/opencode/opencode.jsonc"; echo
eidnara daemon stop 2>&1 | tail -2
