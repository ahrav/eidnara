#!/bin/bash
# The README's steps behind the install, for the base home $1 (made empty here) of seat h339, after seat h299's rig:
# pi install, eidnara doctor --harness pi --force, eidnara setup --harness pi, eidnara setup --harness opencode.
S=/data/tsw/tmp/h339.XSr9SL
home=$1
rm -rf "$home"; mkdir -p "$home" "$S/t"
export HOME=$home PATH=/opt/node/line-24/bin:$S/i/node_modules/.bin:$S/g/bin:/usr/local/bin:/usr/bin:/bin TERM=xterm-256color LANG=C.UTF-8 TMPDIR=$S/t
export XDG_DATA_HOME=$S/d/setup
mkdir -p "$XDG_DATA_HOME"; chmod 700 "$XDG_DATA_HOME"
export AWS_ACCESS_KEY_ID=AKIDH339SCRIPTEDONLY AWS_SECRET_ACCESS_KEY=h339/scripted+only/secret AWS_REGION=us-east-1 HTTPS_PROXY=http://127.0.0.1:18339 NODE_EXTRA_CA_CERTS=$S/peer-0/cert.pem
cd "$S/i" || exit 9
pi install "$PWD/node_modules/@eidnara/pi" 2>&1 | tail -1
eidnara doctor --harness pi --force 2>&1 | grep -E 'Summary|FAIL'
/usr/bin/bun $S/rig/tty.ts 60000 $S/rig/steps-pi6.json -- eidnara setup --harness pi 2>&1 | tail -25
/usr/bin/bun $S/rig/tty.ts 60000 $S/rig/steps-oc3.json -- eidnara setup --harness opencode 2>&1 | tail -25
cat "$home/.pi/agent/settings.json"; cat "$home/.config/opencode/opencode.jsonc"; echo; cat "$home/.config/eidnara/eidnara.jsonc"
eidnara daemon stop 2>&1 | tail -2
