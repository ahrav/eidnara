#!/bin/bash
# table.sh <log> : a record of a walk log in three lines (seat h370): the line typed, what both streams said (cut),
# the exit status, what `workspace show` saw move, and whether a neighbour's rows differ.
awk '
function cut(s, n) { return length(s) > n ? substr(s, 1, int(n / 2)) " [...] " substr(s, length(s) - int(n / 2) + 1) : s }
function flush() {
  if (id == "") return
  gsub(/eidnara-host workspace: /, "", err); gsub(/eidnara-host gateway: /, "", err)
  printf "%s [%s] %s\n", id, sh, means
  printf "    $ %s\n", cut(line, 330)
  printf "    out: %s\n", (out == "" ? "(nothing)" : cut(out, 420))
  printf "    err: %s\n", (err == "" ? "(nothing)" : cut(err, 420))
  printf "    exit %s; show moved:%s; neighbours%s\n", rc, moved, nb
  id = ""
}
/^## / { flush(); id = $2; sh = $0; sub(/^## [^ ]+ \(/, "", sh); sub(/\).*$/, "", sh); sub(/shell of root /, "", sh); sub(/root d, the build of 960b51ea0/, "d", sh); out = ""; err = ""; nb = ""; mode = ""; next }
/^means: / { means = substr($0, 8); next }
/^\$ / { line = substr($0, 3); mode = ""; next }
/^stdout: / { out = substr($0, 9); mode = "out"; next }
/^stderr: / { err = substr($0, 9); mode = "err"; next }
/^exit: / { rc = substr($0, 7); mode = ""; next }
/^show before: / { mode = ""; next }
/^show after: / { next }
/^show moved:/ { moved = substr($0, 12); next }
/^rows of root / {
  r = $4; sub(/:/, "", r); w = $0; sub(/.*by workspace: /, "", w); gsub(/\|/, "", w)
  n = split(w, parts, "; "); bad = ""
  for (i = 1; i <= n; i++) if (parts[i] ~ /DIFFER/ && parts[i] !~ /^T-|^arrived/) bad = bad " " parts[i]
  nb = nb " " r ": " (bad == "" ? "rows equal" : "DIFFER (" bad " )") ";"
  next
}
mode == "out" && NF { out = out " | " $0; next }
mode == "err" && NF { err = err " | " $0; next }
END { flush() }' "$1"
