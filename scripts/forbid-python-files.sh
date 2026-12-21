#!/usr/bin/env bash
# Usage: forbid-python-files.sh
#
# The repository holds no Python. This refuses a tracked file whose name ends
# in `.py`, `.pyi`, `.pyw`, or `.ipynb`, or whose first line is a `#!` line
# that starts a Python interpreter, in any letter case: `python` or `pypy`,
# with or without a path, `env`, a version, or arguments.
# No pattern here reads a source line, so text that mentions Python or starts
# an interpreter passes; review holds the rule that no tool or script starts
# one.
# It reads the index, so CI and the pre-commit hook apply one rule to one
# list. It has no allow-list and no setting.
#
# Exit 1 with each offending path named, 2 on a tool failure.
set -euo pipefail
# Bytes, not characters: a name or a line with a byte outside UTF-8 is matched as
# it stands, and `-i` folds ASCII letters alone.
export LC_ALL=C
trap 'echo "forbid-python-files: a command failed with exit $?" >&2; exit 2' ERR

# An `env` word before the command: `-u NAME` and `-C DIR` take an operand, so
# no other alternative may take a bare `-u` or `-C`.
ENV_WORD='(-[uC][[:space:]]+[^[:space:]]+|-[uC][^[:space:]]+|-[^uC[:space:]][^[:space:]]*|[A-Za-z_][A-Za-z0-9_]*=[^[:space:]]*)'
NAME='(python|pypy)([0-9]+(\.[0-9]+)*)?'
SHEBANG="^#![[:space:]]*([^[:space:]]*/)?(env([[:space:]]+$ENV_WORD)*[[:space:]]+([^[:space:]=]*/)?)?$NAME([[:space:]]|\$)"

# `git grep` exits 1 on no match. It reports a blob it cannot read on stderr and
# still exits 0 or 1, so any word on stderr is a failure too.
search() {
  local status=0 errors
  { errors=$(git grep --cached --no-color -E "$@" 2>&1 >&3) || status=$?; } 3>&1
  [ "$status" -le 1 ] && [ -z "$errors" ] || { printf '%s\n' "$errors" >&2; return 2; }
}

# Every path below is relative to the repository root.
cd "$(git rev-parse --show-toplevel)"

# A command substitution runs without errexit and without the ERR trap: the `&&`
# join carries a failed pass to the assignment, where the trap turns it into
# exit 2. The first-line pass reads only blobs that hold such a line, binary
# ones too. `sed` and `grep -c` read to the end: a reader that stops early
# breaks the pipe of a large blob or a long line, and that is a failed read.
offenders=$(
  { git ls-files -z | { grep -z -i -E -e '\.(py|pyi|pyw|ipynb)$' || [ $? -eq 1 ]; } | tr '\0' '\n'; } &&
    search -a -l -z -i -e "$SHEBANG" |
    while IFS= read -r -d '' file; do
      count=$(git cat-file blob ":0:$file" | sed -n 1p | { grep -c -i -E -e "$SHEBANG" || [ $? -eq 1 ]; }) || exit 2
      [ "$count" -eq 0 ] || printf '%s\n' "$file"
    done
)
if [ -n "$offenders" ]; then
  echo "forbidden Python in tracked files:" >&2
  printf '%s\n' "$offenders" | sort -u >&2
  echo "The repository holds no Python. Remove each file named above: its name ends in .py, .pyi," >&2
  echo ".pyw, or .ipynb, or its first line is a #! line that starts a Python interpreter." >&2
  exit 1
fi
