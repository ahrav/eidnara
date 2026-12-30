#!/bin/sh
# The outside seat h333's batch: one `flip.sh` for each row of a table and each harness of the row, several at once.
#   batch.sh <scratch> <table> <at once>
# A row: name, harnesses, overlay, members to unset, tools to leave out of the inputs for opencode and for pi, and `1`
# where no turn waits for the capture queue, and the means where they are not `eidnara` alone; `-` stands for nothing.
# A run is named by its row, filled with `_` to 17 bytes, and `-o` or `-p`.
set -u
S=$1; TABLE=$2; AT_ONCE=$3
KIT=$(cd "$(dirname "$0")" && pwd)
JOBS=$S/jobs.$$
mkdir -p "$JOBS"
TAB=$(printf '\t')
grep -v '^#' "$TABLE" | while IFS="$TAB" read -r name harnesses overlay unset without_opencode without_pi nowait means; do
    for harness in $harnesses; do
        without=$without_opencode
        [ "$harness" = pi ] && without=$without_pi
        [ "$unset" = - ] && unset=
        [ "$without" = - ] && without=
        [ "${nowait:--}" = - ] && nowait=
        [ "${means:--}" = - ] && means=
        # Every run's name is 19 bytes long: the requests hold the arm's path, and the report counts their bytes.
        run="$(printf '%-17s' "$name" | tr ' ' '_')-$(printf %.1s "$harness")"
        printf "H333_MEANS='%s' exec '%s/flip.sh' '%s' '%s' '%s' '%s' '%s' '%s' '%s'\n" "$means" "$KIT" "$S" "$run" "$harness" "$overlay" "$unset" "$without" "$nowait" > "$JOBS/$name-$harness.sh"
    done
done
find "$JOBS" -name '*.sh' | sort | xargs -P "$AT_ONCE" -n 1 sh
rm -rf "$JOBS"
