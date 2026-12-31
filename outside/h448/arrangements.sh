#!/usr/bin/env bash
# The outside seat h448, part 3: each arrangement put into the checkout's case directories, the lanes run over it by
# seams.sh, and the checkout's directories brought back. usage: arrangements.sh <work of mistakes.sh> <target dir> <id>...
set -u
WORK=$1; TARGET=$2; shift 2
HERE=$(cd "$(dirname "$0")" && pwd); ROOT=$(cd "$HERE/../.." && pwd)
V1="$ROOT/crates/portable-conformance/fixtures"; V2="$ROOT/crates/portable-conformance/fixtures-version-2"
NAME=shared-case-2-corrected-twice.json; BASE="$HERE/cases/base/$NAME"
clean() { git -C "$ROOT" clean -fdq -- crates/portable-conformance/fixtures crates/portable-conformance/fixtures-version-2; }
for id in "$@"; do
  clean
  case $id in
    1-new-file-in-the-release-directory) cp "$BASE" "$V1/$NAME";;
    2-new-file-in-version-2-directory) sed -e 's/"versions": \[1\]/"versions": [2]/' -e '2s/the second correction"/the second correction, under version 2"/' "$BASE" > "$V2/$NAME";;
    3-capability-of-the-template-in-the-release-directory) cp "$WORK/55-capability-of-the-template/$NAME" "$V1/$NAME";;
    4-misspelled-capability-in-the-release-directory) cp "$WORK/53-capability-of-another-source/$NAME" "$V1/$NAME";;
    5-file-name-with-another-prefix) cp "$BASE" "$V1/shared_case-2-corrected-twice.json";;
    6-editor-swap-file-in-the-release-directory) printf 'b0VIM 9.1' > "$V1/.shared-case-2-outside-a-repository.json.swp";;
    7-version-3-in-the-release-directory) cp "$WORK/30-version-3/$NAME" "$V1/$NAME";;
    *) echo "no arrangement $id"; continue;;
  esac
  echo "== $id"; "$HERE/seams.sh" "$id" "$TARGET"
done
clean
