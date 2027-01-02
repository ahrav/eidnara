#!/usr/bin/env bash
set -eu -o pipefail
cli=${1:?pass the absolute path to packages/fs-observer/src/cli.ts}
d=$(mktemp -d "${TMPDIR:?}/git-poll.XXXXXX")
cd "$d"
export HOME="$d/home" XDG_CONFIG_HOME="$d/config" XDG_DATA_HOME="$d/data"
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1 GIT_TERMINAL_PROMPT=0 GIT_ALLOW_PROTOCOL=file
export GIT_AUTHOR_NAME=Fixture GIT_AUTHOR_EMAIL=fixture@example.invalid
export GIT_COMMITTER_NAME=Fixture GIT_COMMITTER_EMAIL=fixture@example.invalid
export GIT_AUTHOR_DATE=2026-12-01T12:00:00Z GIT_COMMITTER_DATE=2026-12-01T12:00:00Z
mkdir -p "$HOME" "$XDG_CONFIG_HOME" "$XDG_DATA_HOME" "$d/artifacts"
git init -qb main "$d/upstream"
git -C "$d/upstream" commit --allow-empty -qm A
base=$(git -C "$d/upstream" rev-parse HEAD)
git -C "$d/upstream" branch base-at-A
git -C "$d/upstream" commit --allow-empty -qm B
git -C "$d/upstream" commit --allow-empty -qm C
tip=$(git -C "$d/upstream" rev-parse HEAD)
printf 'directory=%s base=%s head=%s\n' "$d" "$base" "$tip"
printf 'null\n' > "$d/artifacts/empty.scalar"
poll() {
    local name=$1 repo=$2 prev=$3 out="$d/artifacts/$1" rc=0 ancestry=0
    test "$(git -C "$repo" rev-parse HEAD)" = "$tip"
    git -C "$repo" merge-base --is-ancestor "$base" HEAD 2> "$out.git-stderr" || ancestry=$?
    jq -cn --slurpfile s "$d/artifacts/$prev.scalar" --arg repo "$repo" --arg base "$base" \
        '{scalar:$s[0],config:{kind:"git_commit_after",repo_path:$repo,sha:$base}}' > "$out.input"
    timeout 10s bun "$cli" < "$out.input" > "$out.stdout" 2> "$out.stderr" || rc=$?
    if [ "$rc" -eq 0 ]; then
        test ! -s "$out.stderr"
        jq -e --arg base "$base" --arg tip "$tip" 'all(.events[]; .kind == "git_commit_after" and .observed.sha == $tip and .observed.after_sha == $base)' "$out.stdout" > /dev/null
        jq -c '.scalar' "$out.stdout" > "$out.scalar"
        printf '%-26s %8s %5d %5d %s\n' "$name" "$ancestry" "$rc" "$(jq '.events | length' "$out.stdout")" '-'
    else
        test ! -s "$out.stdout"
        printf '%-26s %8s %5d %5s %s\n' "$name" "$ancestry" "$rc" '-' "$(jq -er '.code' "$out.stderr")"
    fi
}
printf '%-26s %8s %5s %5s %s\n' 'phase' 'git_exit' 'exit' 'count' 'error'
poll full-first "$d/upstream" empty
poll full-repeat "$d/upstream" full-first
poll full-replay "$d/upstream" empty
cmp <(jq -c '[.events[].id]' "$d/artifacts/full-first.stdout") <(jq -c '[.events[].id]' "$d/artifacts/full-replay.stdout")
git clone -q --single-branch --depth=1 "file://$d/upstream" "$d/client"
poll base-missing "$d/client" empty
git -C "$d/client" fetch -q --depth=1 origin refs/heads/base-at-A:refs/heads/base-at-A
git -C "$d/client" cat-file -e "$base^{commit}"
poll endpoints-no-parents "$d/client" empty
git -C "$d/client" fetch -q --deepen=1 origin main
poll one-parent-arrived "$d/client" endpoints-no-parents
git -C "$d/client" fetch -q --unshallow origin main
poll complete-carried "$d/client" one-parent-arrived
poll complete-repeat "$d/client" complete-carried
poll complete-fresh "$d/client" empty
poll complete-fresh-repeat "$d/client" complete-fresh
