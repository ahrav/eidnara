#!/bin/bash
# mkws.sh <dir>: a project directory with one fixed commit, equal in every workspace of the fixture.
set -euo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
dir="$1"
mkdir -p "$dir"
cd "$dir"
[ -d .git ] && exit 0
cp "$SCR/fx/EVIDENCE.md" EVIDENCE.md
printf '# app\n\nThe order service.\n' > README.md
export GIT_AUTHOR_NAME=fixture GIT_AUTHOR_EMAIL=fixture@example.invalid GIT_COMMITTER_NAME=fixture GIT_COMMITTER_EMAIL=fixture@example.invalid
export GIT_AUTHOR_DATE='2026-11-04T00:00:00Z' GIT_COMMITTER_DATE='2026-11-04T00:00:00Z'
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null
git init -q -b main .
git add EVIDENCE.md README.md
git commit -q -m 'first commit'
git rev-parse HEAD
