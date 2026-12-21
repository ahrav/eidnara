#!/usr/bin/env bash
# Usage: forbid-python-files.sh
#
# The repository holds no Python. This refuses:
#   - a tracked file whose name ends in `.py`, `.pyi`, `.pyw`, or `.ipynb`, or
#     whose first line is a `#!` line that starts a Python interpreter, in any
#     letter case: `python` or `pypy`, with or without a path, `env`, a
#     version, or arguments;
#   - a line that starts one by a literal name, in a few plain spellings: in a
#     `*.rs` file `Command::new` with the program; in a TypeScript or
#     JavaScript file `spawn`, `spawnSync`, `execSync`, `execFile`, or
#     `execFileSync` with the program first; and the program as a command in a
#     shell script, a tracked hook, a workflow `run:` or `shell:`, or a
#     `package.json` string, at the start or after `;`, `&`, `|`, `(`, `exec`,
#     or `env`. The program is `python` or `pypy`, with or without a path and
#     a version.
# The name and first-line rules hold for every tracked file. The start rule is
# a net for plain spellings, not a parser. It leaves unseen a program held in a
# variable or built at run time, a program on a later line than its call, bare
# `exec(`, a shell template, an object-form spawn, a raw Rust string, a quoted
# command word, a workflow step in flow style, and a command after a shell
# keyword or an assignment; review holds those. Full-line comments pass, and
# so do prose, fixtures, and data
# that only mention Python, except where the text stands in a place the
# patterns read as a command: a call spelled inside a string of a source file,
# the program after a separator inside a quoted string or in a comment that
# follows code, at the start of a line of a here-document or a text block, or
# as the first word of any `package.json` string value.
# It reads the index, so CI and the pre-commit hook apply one rule to one
# list. It has no allow-list and no setting.
#
# Exit 1 with each offending path named, 2 on a tool failure.
set -euo pipefail
# Bytes, not characters: a name or a line with a byte outside UTF-8 is matched as
# it stands, and `-i` folds ASCII letters alone.
export LC_ALL=C
# A caller such as an editor exports these to change what a pathspec means: with
# the first three the pathspecs below match no nested file, or none at all, and
# the fourth folds their case.
unset GIT_LITERAL_PATHSPECS GIT_GLOB_PATHSPECS GIT_NOGLOB_PATHSPECS GIT_ICASE_PATHSPECS
trap 'echo "forbid-python-files: a command failed with exit $?" >&2; exit 2' ERR

# An `env` word before the command: `-u NAME` and `-C DIR` take an operand, so
# no other alternative may take a bare `-u` or `-C`.
ENV_WORD='(-[uC][[:space:]]+[^[:space:]]+|-[uC][^[:space:]]+|-[^uC[:space:]][^[:space:]]*|[A-Za-z_][A-Za-z0-9_]*=[^[:space:]]*)'
NAME='(python|pypy)([0-9]+(\.[0-9]+)*)?'
SHEBANG="^#![[:space:]]*([^[:space:]]*/)?(env([[:space:]]+$ENV_WORD)*[[:space:]]+([^[:space:]=]*/)?)?$NAME([[:space:]]|\$)"
QUOTE="[\"'\`]"
# A quoted program may hold `=` in its path; a command word that holds one is
# an assignment.
PROGRAM="([^[:space:]\"'\`]*/)?$NAME"
COMMAND="[[:space:]]*((exec|env)[[:space:]]+)?([^[:space:]=\"'\`]*/)?$NAME"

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
# joins carry a failed pass to the assignment, where the trap turns it into
# exit 2. The first-line pass reads only blobs that hold such a line, binary
# ones too. `sed` and `grep -c` read to the end: a reader that stops early
# breaks the pipe of a large blob or a long line, and that is a failed read.
offenders=$(
  { git ls-files -z | { grep -z -i -E -e '\.(py|pyi|pyw|ipynb)$' || [ $? -eq 1 ]; } | tr '\0' '\n'; } &&
    search -a -l -z -i -e "$SHEBANG" |
    while IFS= read -r -d '' file; do
      count=$(git cat-file blob ":0:$file" | sed -n 1p | { grep -c -i -E -e "$SHEBANG" || [ $? -eq 1 ]; }) || exit 2
      [ "$count" -eq 0 ] || printf '%s\n' "$file"
    done &&
    search -n -a -e "Command::new\\([[:space:]]*\"$PROGRAM\"" --and --not -e '^[[:space:]]*//' -- '*.rs' &&
    search -n -a -e "(spawn|spawnSync|execSync|execFile|execFileSync)\\([[:space:]]*\\[?[[:space:]]*$QUOTE$PROGRAM($QUOTE|[[:space:]])" \
      --and --not -e '^[[:space:]]*(//|/?\*([^*]|\*[^/])*(\*/)?[[:space:]]*$)' -- '*.ts' '*.tsx' '*.js' '*.mjs' '*.cjs' &&
    search -n -a -e "(^|[;&|(])$COMMAND([[:space:]\"']|\$)" --and --not -e '^[[:space:]]*#' -- '*.sh' .githooks &&
    search -n -a -e "(^[[:space:]]*(-[[:space:]]+)?(run|shell):[[:space:]]*[\"']?|^|[;&|(])$COMMAND([[:space:]\"']|\$)" \
      --and --not -e '^[[:space:]]*#' -- .github/workflows &&
    search -n -a -e "(:[[:space:]]*\"|[;&|(])$COMMAND([[:space:]]|\\\\?\")" -- '*package.json'
)
if [ -n "$offenders" ]; then
  echo "forbidden Python in tracked files:" >&2
  printf '%s\n' "$offenders" | sort -u >&2
  echo "The repository holds no Python. Remove each file named above (its name ends in .py, .pyi," >&2
  echo ".pyw, or .ipynb, or its first line is a #! line that starts a Python interpreter) and each" >&2
  echo "line that starts one." >&2
  exit 1
fi
