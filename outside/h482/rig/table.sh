#!/bin/bash
# table.sh <prefix> <log>: every record of one log of the seat h482 in one line:
# <prefix>-R<n> [root] note | the line typed (without `eidnara-host workspace`) | standard output | standard error, the
# often repeated sentences by their short names of the legend | the exit status.
prefix=$1; log=$2
awk -v P="$prefix" '
function flush() {
  if (id == "") return
  gsub(/^\$ eidnara-host workspace /, "", cmd); gsub(/^\$ eidnara-host /, "", cmd)
  gsub(/ --operator op-h482/, "", cmd)
  e = err
  gsub(/eidnara-host workspace: /, "", e); gsub(/; data root: \$S\/[a-z]/, "", e)
  if (e == "read; nothing was written") e = "[read]"
  gsub(/the workspace is archived; its memory is kept and its people are served as with memory off, but a mark of theirs is refused as well; `workspace restore` ends it/, "[archived]", e)
  gsub(/the file holds this workspace.s memories and nothing of another; keep it as you keep the data root/, "[written]", e)
  gsub(/each live memory that this import stored stands here as a seeded statement does: a read labels it as inferred/, "[stands]", e)
  gsub(/left behind are records kept for a person whom no --principal named/, "[left behind]", e)
  gsub(/the workspace is open again; the memory that it holds is served as before the archive/, "[open again]", e)
  gsub(/the delete is applied; it does not reach the stored history and prompt text of a session, the project.s notes, a stored source message of a session that stands, a page that an earlier build freed, or a copy of a waiting message.s text in a gap of the Memory Store.s file/, "[delete applied]", e)
  gsub(/the erase is applied; it does not reach the stored history and prompt text of a session that was shown the memory, a stored source message that it cites and that its session or another memory still holds, or a page that an earlier build freed/, "[erase applied]", e)
  gsub(/this data root already holds that memory.s id, in another workspace or in a record that is hidden here/, "[held]", e)
  gsub(/run the same command again in a few seconds; the memor(y.s text is|ies that the delete took have their text) replaced in the store[^|]*/, "[again in a few seconds]", e)
  o = out; gsub(/,"left_out":\{"hidden":0,"disputed":0,"stale":0,"erased":0,"joined":0,"daemon_written":0\}/, ",\"left_out\":all 0", o)
  if (e ~ /^usage|eidnara-host: --directory requires/) e = substr(e, 1, 80) " ... (the usage text)"
  printf "%s-%s [%s] %s | `%s` | %s | %s | %s\n", P, id, root, note, cmd, o, e, st
  id = ""
}
/^### R/ { flush(); id = $2; root = $5; sub(/\]/, "", root); note = $0; sub(/^### R[0-9]+ [0-9:]+ \[root [a-z]\] ?/, "", note); cmd = ""; out = ""; err = ""; st = ""; mode = ""; next }
/^\$ eidnara-host/ { cmd = $0; next }
/^stdout: / { out = substr($0, 9); mode = "o"; next }
/^stderr: / { err = substr($0, 9); mode = "e"; next }
/^exit: / { st = "exit " $2; mode = ""; next }
/^lines with an author/ { flush(); print "   " $0; next }
/^$/ { next }
{ if (mode == "o") out = out " / " $0; else if (mode == "e") err = err " / " $0 }
END { flush() }
' "$log" | sed 's/(empty)/-/g'
