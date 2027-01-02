#!/bin/bash
# run-cell.sh HARNESS CELL [SUFFIX] : one cell of the walk, with its log in $H586_ROOM/runlogs.
# H586_ROOM is the room that make-room.sh made. Beside it these pass through to the driver:
#   H586_INSTALL     another directory in which `npm install` of a build's five tarballs ran (default: the room's)
#   H586_TURN_MS     the wait ahead of each message she sends (a person: 1500)
#   H586_SUMMARY_MS  how long the scripted summarizer's answer is kept back (a real one: 20000)
#   H586_LINES       the lines of each of the six tool outputs (default 40, which is 3.4 KB)
# The pinned Node.js 24.24.0, Bun 1.3.14, npm and OpenCode 1.19.6 stand on PATH; no provider's variable is passed on.
set -u
: "${H586_ROOM:?name the room}"
HERE=$(cd "$(dirname "$0")" && pwd)
export TMPDIR="$H586_ROOM/t" H586_SUFFIX="${3:-}"
unset ANTHROPIC_API_KEY OPENAI_API_KEY AWS_PROFILE AWS_ACCESS_KEY_ID AWS_SECRET_ACCESS_KEY AWS_SESSION_TOKEN AWS_BEARER_TOKEN_BEDROCK AWS_REGION AWS_DEFAULT_REGION
mkdir -p "$TMPDIR" "$H586_ROOM/runlogs"
cd "$HERE/../../packages/e2e-tests" || exit 9
log="$H586_ROOM/runlogs/$1-$2${3:-}.log"
timeout 1500 bun "$HERE/driver.ts" "$1" "$2" > "$log" 2>&1
echo "exit=$?" >> "$log"
