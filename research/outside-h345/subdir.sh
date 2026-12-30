#!/bin/sh
# Seat h345: a session's project that is a folder inside a checkout (as an OpenCode session started below the root
# has it), across acts of git that remove that folder and make it again (research file).
# usage: subdir.sh <empty work dir>
set -eu
W=$1
G="git -c user.name=h345 -c user.email=h345@example.invalid -c init.defaultBranch=main"
export GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=/dev/null
line() { echo "ino=$(stat -c %i "$1") born=$(stat -c %w "$1" | cut -d' ' -f1-2 | tr ' ' T) mark=$(getfattr -n user.h345.place --only-values "$1" 2>/dev/null || echo none)"; }
run() { # title, act
    mkdir -p "$W/r/packages/x"; echo a > "$W/r/packages/x/a.txt"; echo top > "$W/r/README.md"
    (cd "$W/r" && $G init -q && $G add -A && $G commit -q -m first && $G checkout -q -b other && $G rm -q -r packages/x && $G commit -q -m "x goes" && $G checkout -q main)
    setfattr -n user.h345.place -v first "$W/r/packages/x"; setfattr -n user.h345.place -v first-root "$W/r"
    sub=$(line "$W/r/packages/x"); top=$(line "$W/r")
    (cd "$W/r" && eval "$2")
    echo "== $1"
    echo "   the folder below the root, before: $sub"
    echo "   the folder below the root, after:  $(line "$W/r/packages/x")"
    echo "   the checkout's root, before: $top"
    echo "   the checkout's root, after:  $(line "$W/r")"
    rm -rf "$W/r"
}
run "a branch without the folder checked out, and the first branch again" "$G checkout -q other && $G checkout -q main"
run "the folder's files stashed with the untracked ones and popped (the folder holds an untracked file alone)" "$G rm -q -r --cached packages/x && $G commit -q -m untrack && $G stash -q -u && $G stash pop -q"
run "a commit, a file added and one removed inside the folder" "echo b > packages/x/b.txt && rm packages/x/a.txt && $G add -A && $G commit -q -m change"
run "git clean -fdx with a build folder beside it" "mkdir -p packages/x/build && echo o > packages/x/build/o && $G clean -q -fdx"
