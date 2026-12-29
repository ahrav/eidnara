#!/bin/bash
# The README's steps behind the install, for a home $1 (made empty here) and an install directory $2 (i-rel, i-tip, iu-...):
# pi install, eidnara doctor --harness pi --force, eidnara setup --harness pi, eidnara setup --harness opencode.
S=/data/tsw/tmp/h288.RugW
home=$1; install=$2
rm -rf "$home"; mkdir -p "$home"
export HOME=$home PATH=/opt/node/line-24/bin:$S/$install/node_modules/.bin:$S/h/g/bin:/usr/local/bin:/usr/bin:/bin TERM=xterm-256color LANG=C.UTF-8 TMPDIR=$S/t
export AWS_ACCESS_KEY_ID=AKIDH288SCRIPTEDONLY AWS_SECRET_ACCESS_KEY=h288/scripted+only/secret AWS_REGION=us-east-1 HTTPS_PROXY=http://127.0.0.1:18288 NODE_EXTRA_CA_CERTS=$S/peer/cert.pem
cd "$S/$install" || exit 9
pi install "$PWD/node_modules/@eidnara/pi" 2>&1 | tail -1
eidnara doctor --harness pi --force 2>&1 | grep -E 'Summary|FAIL' 
/usr/bin/bun $S/rig/tty.ts 60000 $S/rig/steps-pi6.json -- eidnara setup --harness pi 2>&1 | grep -E 'HistorySummarizer:|exit' | tail -2
/usr/bin/bun $S/rig/tty.ts 60000 $S/rig/steps-oc3.json -- eidnara setup --harness opencode 2>&1 | grep -E 'Fold authority|exit' | tail -2
cat "$home/.pi/agent/settings.json"; cat "$home/.config/opencode/opencode.jsonc"; echo
