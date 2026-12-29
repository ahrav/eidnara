#!/bin/bash
# Seat h250: makes one condition's directory: a home, a clone of the tip, a log directory and the person's env file.
# usage: mkcond.sh <name>   (extra lines for env.sh are appended by the caller)
set -eu
S=$(cat ~/research/outside/scratch-path.txt)
name=$1
C=$S/c/$name
mkdir -p "$C/home" "$C/log" "$C/t"
if [ ! -d "$C/src/.git" ]; then
  git clone -q --no-checkout /data/tsw/checkout "$C/src"
  git -C "$C/src" fetch -q /data/tsw/checkout refs/remotes/origin/main
  git -C "$C/src" checkout -q --detach 532923fca776c43ba5387160766a2edce79a460a
fi
cat > "$C/env.sh" <<ENV
# The person's shell of seat h250, condition $name. Sourced by each command of the walk.
for v in \$(env | cut -d= -f1 | grep -E '^(PI_|AWS_|ANTHROPIC_|OPENAI_|GEMINI_|OPENCODE_|XDG_|EIDNARA_|BUN_|NODE_|npm_|CLAUDE|TSW_|CARGO_|RUST)'); do unset "\$v"; done
export C=$C
export HOME=$C/home
export RUSTUP_HOME=/home/tsw/.rustup
export PATH=/opt/node/line-24/bin:$C/home/g/bin:/usr/local/bin:/usr/bin:/bin
export npm_config_prefix=$C/home/g
export TERM=xterm-256color
export LANG=C.UTF-8
export TMPDIR=$C/t
ENV
echo "$C"
