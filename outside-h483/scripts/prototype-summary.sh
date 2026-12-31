#!/usr/bin/env bash
# Outside seat h483: one line a row of the prototype's run: row, ran or not, seconds of its steps, and what it read.
awk '
/^row [0-9]+ / { if (n != "") print n "\t" state "\t" secs "\t" said; n = $2; state = "ran"; secs = ""; said = ""; next }
/^  ran in / { secs = secs (secs == "" ? "" : "+") $3; next }
/^  not run/ { state = "not run"; line = $0; sub(/^  not run( in [0-9.]+ s)?: /, "", line); said = line; if ($3 == "in") secs = secs (secs == "" ? "" : "+") $4; next }
/^  probe |^  the build.s report/ { line = $0; sub(/^  /, "", line); sub(/ for the case of .*/, "", line); said = line; next }
END { if (n != "") print n "\t" state "\t" secs "\t" said }
' "$1"
