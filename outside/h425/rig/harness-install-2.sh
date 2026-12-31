#!/bin/bash
# Seat h425: further harness releases for the handshake alone, each under a prefix of its own.
S=/data/tsw/tmp/h425.NqDb
export HOME=$S/nh
export PATH=/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin
export TMPDIR=$S/t
inst() { name=$1; shift; npm_config_prefix=$S/g/$name npm install -g "$@" 2>&1 | tail -1; ls $S/g/$name/bin; }
inst gemini010 @google/gemini-cli@0.10.0 &
inst gemini020 @google/gemini-cli@0.20.0 &
inst qwen @qwen-code/qwen-code@0.35.1 &
inst claude @anthropic-ai/claude-code@2.1.358 &
inst copilot @github/copilot@1.0.129 &
inst codex047 @openai/codex@0.47.0 &
inst codex121 @openai/codex@0.121.0 &
wait
echo HARNESS-DONE
