#!/bin/bash
# Seat h258: Pi's terminal interface on the release in use: a typed line, /eidnara-status, a list, /todos, /quit. bash pitui.sh <tag>
S=/data/tsw/tmp/h258.i2UgIP
source /home/tsw/research/outside/rig/env.sh p || exit 9
cd "$HOME/work/shop" || exit 8
echo "tui-p-$1" > "$S/peer-p/cell"
echo "--- $(date -u +%T) $(pi --version)"
timeout 120 /usr/bin/bun /home/tsw/research/outside/rig/tty.ts 75000 "$S/pi-tui-steps.json" -- pi --model amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0 > "$S/out/tui-p-$1.txt" 2>&1
echo "--- $(date -u +%T) done: $(tail -n 1 "$S/out/tui-p-$1.txt")"
