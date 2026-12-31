#!/usr/bin/env bash
# Outside seat h452: road 2 of an author, a workflow file written from nothing with the refusals of `--plan` as the
# one teacher. Each try is the file as the author has it, and under it what the command said. The author changes one
# thing a try, by what the refusal before it named. Usage: learn.sh <scratch dir with labels.json and truth.json> > learn.txt
set -uo pipefail
D="$(realpath "$1")"
HERE="$(cd "$(dirname "$0")" && pwd)"
export PATH=/opt/node/line-24/bin:$PATH
cd "$HERE/../packages/e2e-tests" || exit 1
n=0
try() {
    n=$((n+1)); printf '%s' "$1" > "$D/workflow.json"
    printf 'try %02d  %s\n        ' "$n" "$1"
    bun ../../outside-h452/run.ts "$D" --plan 2>&1 | grep -v '^h452 run:' | sed "s|$D/workflow.json: ||" | grep -v '^$' | tr '\n' '|' | sed 's/|$//; s/|/ | /g'
    echo
}
HEAD='{"schema":"eval-compare-workflow/v1","id":"w","outcome":{"rule":"whole_word","abstain":"UNKNOWN"},"projects":'
DATE='"commit_date":"2026-12-31T12:00:00Z"'
try ''
try '{}'
try '{"schema":1}'
try '{"schema":1,"id":"","outcome":{},"projects":{},"tasks":[]}'
try '{"schema":"eval-compare-workflow/v1","id":"","outcome":{},"projects":{},"tasks":[]}'
try '{"schema":"eval-compare-workflow/v1","id":"w","outcome":{},"projects":{},"tasks":[]}'
try '{"schema":"eval-compare-workflow/v1","id":"w","outcome":{"rule":"","abstain":""},"projects":{},"tasks":[]}'
try '{"schema":"eval-compare-workflow/v1","id":"w","outcome":{"rule":"whole_word","abstain":""},"projects":{},"tasks":[]}'
try "$HEAD"'{},"tasks":[]}'
try "$HEAD"'{"fresh":{},"aged":{}},"tasks":[]}'
try "$HEAD"'{"fresh":{"commit_date":"","files":"","sessions":""},"aged":{}},"tasks":[]}'
try "$HEAD"'{"fresh":{'"$DATE"',"files":"","sessions":""},"aged":{}},"tasks":[]}'
try "$HEAD"'{"fresh":{'"$DATE"',"files":{},"sessions":""},"aged":{}},"tasks":[]}'
try "$HEAD"'{"fresh":{'"$DATE"',"files":{},"sessions":[]},"aged":{}},"tasks":[]}'
try "$HEAD"'{"fresh":{'"$DATE"',"files":{},"sessions":[]},"aged":{'"$DATE"',"files":{},"sessions":[]}},"tasks":[]}'
both() { try "$HEAD"'{"fresh":{'"$DATE"',"files":{},"sessions":'"$1"'},"aged":{'"$DATE"',"files":{},"sessions":'"$1"'}},"tasks":'"$2"'}'; }
both '[]' '[{}]'
both '[]' '[{"id":"port","prompt":""}]'
TASKS='[{"id":"port","prompt":"What is the port?"}]'
both '[]' "$TASKS"
both '[{}]' "$TASKS"
both '[[{}]]' "$TASKS"
both '[[{"user":"","steps":""}]]' "$TASKS"
both '[[{"user":"","steps":[]}]]' "$TASKS"
both '[[{"user":"","steps":[{}]}]]' "$TASKS"
both '[[{"user":"","steps":[{"text":""}]}]]' "$TASKS"
both '[[{"user":"","steps":[{"tool":"x"}]}]]' "$TASKS"
both '[[{"user":"What is the port?","steps":[]}]]' "$TASKS"
both '[[{"user":"","steps":[{"text":""}]},"port"]]' "$TASKS"
both '[[{"user":"","steps":[{"text":""}]},{"id":"port"}]]' "$TASKS"
both '[[{"user":"","steps":[{"text":""}]},{"task":"port"}]]' "$TASKS"
both '[[{"task":"port"}]]' "$TASKS"
