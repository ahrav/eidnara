#!/usr/bin/env bash
# Usage: forbid-python-files.sh
#
# The repository holds no Python. This refuses:
#   - a tracked file whose name ends in `.py`, `.pyi`, `.pyw`, or `.ipynb`, or
#     whose first line is a `#!` line that starts a Python interpreter, in any
#     letter case: `python` or `pypy`, with or without a path, `env`, a
#     version, or arguments;
#   - a line that starts a Python interpreter by name: a Rust or TypeScript
#     process spawn whose program is `python` or `python3`, or a path that
#     ends so, and a command with that word in a shell script, a tracked hook,
#     a workflow file, or a `package.json`.
# Prose, fixtures, and data that only mention Python pass. It reads the index,
# so CI and the pre-commit hook apply one rule to one list. It has no
# allow-list and no setting.
#
# Exit 1 with each offending path named, 2 on a tool failure.
set -euo pipefail
# Bytes, not characters: a name or a line with a byte outside UTF-8 is matched as
# it stands, and `-i` folds ASCII letters alone.
export LC_ALL=C
trap 'echo "forbid-python-files: a command failed with exit $?" >&2; exit 2' ERR

ENV_WORD='(-[^[:space:]]*|[A-Za-z_][A-Za-z0-9_]*=[^[:space:]]*)'
SHEBANG="^#![[:space:]]*([^[:space:]]*/)?(env([[:space:]]+$ENV_WORD)*[[:space:]]+([^[:space:]]*/)?)?(python|pypy)[0-9.]*([[:space:]]|\$)"
QUOTE="[\"'\`]"
PROGRAM="([^[:space:]\"'\`]*/)?python3?"

# `grep` and `git grep` exit 1 on no match.
lines() { git grep --cached --no-color -n -I -E "$@" || [ $? -eq 1 ]; }

# Every path below is relative to the repository root.
cd "$(git rev-parse --show-toplevel)"

# `git grep` narrows the first-line pass to blobs that hold such a line, binary
# ones too. `sed` reads each blob to its end: a reader that stops early breaks
# the pipe and fails the pipeline of a large file.
offenders=$(
  { git ls-files -z | { grep -z -i -E -e '\.(py|pyi|pyw|ipynb)$' || [ $? -eq 1 ]; } | tr '\0' '\n'; } &&
    { git grep --cached --no-color -a -l -z -i -E -e "$SHEBANG" || [ $? -eq 1 ]; } |
    while IFS= read -r -d '' file; do
      if git cat-file blob ":0:$file" | sed -n 1p | grep -q -i -E -e "$SHEBANG"; then
        printf '%s\n' "$file"
      fi
    done &&
    lines -e "Command::new\\([[:space:]]*\"$PROGRAM\"" -- '*.rs' &&
    lines -e "(spawn|spawnSync|execSync|execFile|execFileSync)\\([[:space:]]*\\[?[[:space:]]*$QUOTE$PROGRAM($QUOTE|[[:space:]])" \
      -- '*.ts' '*.tsx' '*.js' '*.mjs' '*.cjs' &&
    lines -e "(^|[;&|(]|run:|:[[:space:]]*\")[[:space:]]*((exec|env)[[:space:]]+)?$PROGRAM([[:space:]]|\\\\?\"|\$)" \
      -- '*.sh' .githooks .github/workflows '*package.json'
)
if [ -n "$offenders" ]; then
  echo "forbidden Python in tracked files:" >&2
  printf '%s\n' "$offenders" | sort -u >&2
  echo "The repository holds no Python. Remove each file named above (its name ends in .py, .pyi," >&2
  echo ".pyw, or .ipynb, or its first line is a #! line that starts a Python interpreter) and each" >&2
  echo "line that starts one." >&2
  exit 1
fi
