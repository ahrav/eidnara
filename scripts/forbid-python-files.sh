#!/usr/bin/env bash
# Usage: forbid-python-files.sh
#
# The repository holds no Python. This refuses a tracked file
#   - whose name ends in `.py`, `.pyi`, `.pyw`, or `.ipynb`, or
#   - whose first line begins `#!`, optional blanks, and a path, absolute or
#     relative (a `/` behind any other bytes but blanks and `[`), and holds
#     `python` or `pypy` anywhere behind that, also where a NUL byte stands
#     between the path and the word,
# in any letter case. The first-line rule is one loose pattern and no parse of
# the line: it also refuses a first line that starts another program and holds
# the word behind it, in a path or an argument, and the cure is another path or
# spelling. A first line with no `/` ahead of the word passes, as `#!python3`,
# and so does a Rust inner attribute, which begins `#![`, also behind blanks.
# No pattern here reads a source line: text that mentions Python or starts an
# interpreter passes, and review holds the rule that no tool or script starts one.
# It reads the index, so CI and the pre-commit hook apply one rule to one
# list. It has no allow-list and no setting.
#
# Exit 1 with each offending path named, 2 on a tool failure.
set -euo pipefail
# Bytes, not characters: a name or a line with a byte outside UTF-8 is matched as
# it stands, and `-i` folds ASCII letters alone.
export LC_ALL=C
# The index's own objects: a local replace ref stands another blob in for one.
export GIT_NO_REPLACE_OBJECTS=1
trap 'echo "forbid-python-files: a command failed with exit $?" >&2; exit 2' ERR

# `.` matches no NUL byte in the search, so `(.|[^.])` stands for any byte.
SHEBANG='^#![[:space:]]*[^[:space:][]*/(.|[^.])*(python|pypy)'

# `git grep` exits 1 on no match. It reports a blob it cannot read on stderr and
# still exits 0 or 1, so any word on stderr is a failure too. A caller's tracing
# writes there as well, so the search runs with every trace variable at 0, and
# the three targets of trace2 too, which the global configuration can name. It
# stays in this index, whatever a caller's `submodule.recurse` says.
search() {
  local status=0 errors name
  { errors=$(
    for name in GIT_TRACE2 GIT_TRACE2_EVENT GIT_TRACE2_PERF $(compgen -e GIT_TRACE); do export "$name=0"; done
    git grep --cached --no-color --no-recurse-submodules -E "$@" 2>&1 >&3
  ) || status=$?; } 3>&1
  [ "$status" -le 1 ] && [ -z "$errors" ] || { printf '%s\n' "$errors" >&2; return 2; }
}

# Every path below is relative to the repository root. A caller's relative
# GIT_DIR or GIT_WORK_TREE would name another place from there, so both are
# absolute before the `cd`; its GIT_INDEX_FILE stays as it is.
GIT_DIR=$(git rev-parse --absolute-git-dir)
GIT_WORK_TREE=$(git rev-parse --show-toplevel)
export GIT_DIR GIT_WORK_TREE
cd "$GIT_WORK_TREE"

# A command substitution runs without errexit and without the ERR trap: the `&&`
# join and `pipefail` carry a failed pass to the assignment, where the trap
# turns it into exit 2. The first-line pass reads only blobs that hold such a
# line, binary ones too, and the count reads that line as text: `grep` would
# take a NUL byte in it for a line's end. `sed` and `grep -c` read to the end:
# a reader that stops early breaks the pipe of a large blob or a long line, and
# that is a failed read. So is a count that is no number: an empty count is no
# refusal.
# Both passes hand on names that end in a NUL byte, and the last loop prints a
# line a name, a newline inside it as `\n`: no name is two lines, or none.
offenders=$(
  {
    git ls-files -z | { grep -z -i -E -e '\.(py|pyi|pyw|ipynb)$' || [ $? -eq 1 ]; } &&
      search -a -l -z -i -e "$SHEBANG" |
      while IFS= read -r -d '' file; do
        count=$(git cat-file blob ":0:$file" | sed -n 1p | { grep -a -c -i -E -e "$SHEBANG" || [ $? -eq 1 ]; }) || exit 2
        case "$count" in 0) ;; [1-9]*) printf '%s\0' "$file" ;; *) exit 2 ;; esac
      done
  } | while IFS= read -r -d '' file; do printf '%s\n' "${file//$'\n'/\\n}"; done
)
if [ -n "$offenders" ]; then
  echo "forbidden Python in tracked files:" >&2
  printf '%s\n' "$offenders" | sort -u >&2
  echo "The repository holds no Python. Remove each file named above: its name ends in .py, .pyi," >&2
  echo ".pyw, or .ipynb, or its first line is a #! line that holds python or pypy behind a path." >&2
  exit 1
fi
