#!/usr/bin/env bash
# replay.sh: the existing mechanism on the day the sentence changes. For each first-parent commit since the filed
# tag that touches the page, the tests of the crate `portable-contract` that read the page (tests/bounds.rs and
# tests/answers.rs), as they stood at the commit's parent, are run on the commit's page. A failure means that the
# parent's pins noticed the change, so the author had to move a pin in that commit.
# usage: replay.sh <repository> <scratch directory> <filed tag> <tip>
set -u
repo=${1:?repository}
room=${2:?scratch directory}
filed=${3:?filed tag}
tip=${4:?tip}
page=docs/portable-contract.md
tree="$room/replay-tree"
logs="$room/replay-logs"
table="$room/replay.tsv"
mkdir -p "$logs" || exit 1
git -C "$repo" worktree add --detach "$tree" "$filed" >/dev/null 2>&1 || exit 1
printf 'commit\tswapped_page_exit\tfailed_tests_on_the_commits_page\tparents_own_page_exit\n' > "$table"
for commit in $(git -C "$repo" log --first-parent --reverse --format=%H "$filed..$tip" -- "$page"); do
  git -C "$tree" checkout -q --detach "$commit^1" || exit 1
  run() {
    (cd "$tree" && CARGO_TARGET_DIR="$repo/target" cargo test --locked -p portable-contract --test bounds --test answers 2>&1)
  }
  git -C "$repo" show "$commit:$page" > "$tree/$page"
  run > "$logs/$commit.swapped.log"
  swapped=$?
  failed=$(grep -E '^test .* \.\.\. FAILED$' "$logs/$commit.swapped.log" | awk '{print $2}' | sort -u | tr '\n' ' ')
  git -C "$tree" checkout -q -- "$page" || exit 1
  own=-
  if [ "$swapped" -ne 0 ]; then
    run > "$logs/$commit.own.log"
    own=$?
  fi
  printf '%s\t%s\t%s\t%s\n' "${commit:0:10}" "$swapped" "$failed" "$own" >> "$table"
done
git -C "$repo" worktree remove --force "$tree"
echo done > "$room/replay.done"
