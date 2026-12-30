#!/bin/bash
# Seat h321 (after h258's): one person's two projects and the README's steps behind the install: bash setup.sh <p|o|pr|or> [tag]
S=/data/tsw/tmp/h321.B1pic7
p=$1
tag=${2:-first}
source /home/tsw/research/outside/rig/env.sh "$p" || exit 9
for proj in shop depot; do
  if [ ! -d $HOME/work/$proj/.git ]; then mkdir -p $HOME/work/$proj && cd $HOME/work/$proj && git init -q -b main . && echo "# $proj" > README.md && git add -A && git -c user.name=h321 -c user.email=h321@example.invalid commit -qm first; fi
done
cd $HOME/eidnara-install || exit 8
case "${p:0:1}" in
  p)
    pi install "$PWD/node_modules/@eidnara/pi" > $S/out/pi-install-$p-$tag.txt 2>&1; tail -n 2 $S/out/pi-install-$p-$tag.txt
    eidnara doctor --harness pi --force > $S/out/doctor-force-$p-$tag.txt 2>&1
    timeout 200 /usr/bin/bun /home/tsw/research/outside/rig/auto.ts 180000 -- eidnara setup --harness pi > $S/out/setup-$p-$tag.txt 2>&1
    ;;
  o)
    mkdir -p $HOME/.config/opencode
    if [ ! -f $HOME/.config/opencode/opencode.json ]; then printf '{\n  "$schema": "https://opencode.ai/config.json",\n  "model": "amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0"\n}\n' > $HOME/.config/opencode/opencode.json; fi
    cp $HOME/.config/opencode/opencode.json $S/out/cfg/$p-opencode.json.before-setup-$tag
    timeout 200 /usr/bin/bun /home/tsw/research/outside/rig/auto.ts 180000 -- eidnara setup --harness opencode > $S/out/setup-$p-$tag.txt 2>&1
    ;;
esac
tail -n 6 $S/out/setup-$p-$tag.txt
echo "SETUP-DONE $p $tag $(date -u +%T)"
