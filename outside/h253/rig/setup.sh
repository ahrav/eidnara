#!/bin/bash
# One person's project and the README's steps behind the install: bash setup.sh <person>
S=/data/tsw/tmp/h253.cpI0yr
p=$1
source $S/rig/env.sh "$p" || exit 9
mkdir -p $HOME/work/shop && cd $HOME/work/shop && git init -q -b main . && echo '# shop' > README.md && git add -A && git -c user.name=h253 -c user.email=h253@example.invalid commit -qm first
cd $HOME/eidnara-install || exit 8
case "$p" in
  p*)
    pi install "$PWD/node_modules/@eidnara/pi" 2>&1 | tail -n 2
    eidnara doctor --harness pi --force > $S/out/doctor-force-$p.txt 2>&1
    timeout 170 /usr/bin/bun $S/rig/tty.ts 150000 $S/rig/pi-steps.json -- eidnara setup --harness pi > $S/out/setup-$p.txt 2>&1
    ;;
  o*)
    mkdir -p $HOME/.config/opencode
    printf '{\n  "$schema": "https://opencode.ai/config.json",\n  "model": "amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0"\n}\n' > $HOME/.config/opencode/opencode.json
    cp $HOME/.config/opencode/opencode.json $S/out/cfg/$p-opencode.json.before-setup
    timeout 170 /usr/bin/bun $S/rig/tty.ts 150000 $S/rig/oc-steps.json -- eidnara setup --harness opencode > $S/out/setup-$p.txt 2>&1
    ;;
esac
tail -n 4 $S/out/setup-$p.txt
echo "SETUP-DONE $p"
