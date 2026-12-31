#!/bin/bash
# table.sh <log> [max]: a log of t.sh as the table requests hold it: three lines a record (the line typed; standard
# output; standard error and the exit status), each stream cut at <max> characters with its length where it is cut.
max=${2:-230}
awk -v max="$max" '
function cut(s,   n) { n = length(s); return (n > max) ? substr(s, 1, max) " [... " n " characters]" : s }
/^## /      { id = substr($0, 4); next }
/^who: /    { who = substr($0, 6); next }
/^\$ /      { line = substr($0, 3); next }
/^stdout: / { out = substr($0, 9); mode = "out"; next }
/^stderr: / { err = substr($0, 9); mode = "err"; next }
/^exit: /   { split($0, p, " "); printf "- %s (%s) `%s`\n  - out: %s\n  - err: %s | exit %s\n", id, who, line, (out == "" ? "(empty)" : cut(out)), (err == "" ? "(empty)" : cut(err)), p[2]; out = err = ""; mode = ""; next }
mode == "out" && NF { out = out " / " $0; next }
mode == "err" && NF { err = err " / " $0; next }
' "$1"
