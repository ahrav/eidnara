#!/bin/bash
# table.sh <log>: the records of a log as the table of the seat's requests: one record in two or three lines, with the
# lines that recur replaced by a key in square brackets (the keys stand word for word in part 1 of the table).
S=/data/tsw/tmp/h389.lhcnPC
sed -E \
 -e 's#eidnara-host workspace: the workspace is archived; its memory is kept and its people are served as with memory off, but a mark of theirs is refused as well; `workspace restore` ends it; data root: \$S/a#[ARCHIVED]#' \
 -e 's#eidnara-host workspace: the workspace is open again; the memory that it holds is served as before the archive; data root: \$S/a#[OPEN-AGAIN]#' \
 -e 's#eidnara-host workspace: the delete is applied; it does not reach the stored history and prompt text of a session, the project.s notes, a stored source message of a session that stands, a page that an earlier build freed, or a copy of a waiting message.s text in a gap of the Memory Store.s file; data root: (\$S|/data/tsw/tmp/h389.lhcn)[^ ]*#[DELETED]#' \
 -e 's#eidnara-host workspace: run the same command again in a few seconds; the memories that the delete took have their text replaced in the store; with the cause records memories or waiting messages can be left, and with another cause a file that the cause names may still hold a text; a delete does not reach the stored history and prompt text of a session, the project.s notes, a stored source message of a session that stands, a page that an earlier build freed, or a copy of a waiting message.s text in a gap of the Memory Store.s file; data root: \$S/a#[DELETE-PENDING]#' \
 -e 's#eidnara-host workspace: run the same command again in a few seconds; the memories that the delete took have their text r \.\.\.#[DELETE-PENDING]#' \
 -e 's#eidnara-host workspace: the erase is applied; it does not reach the stored history and prompt text of a session that was shown the memory, a stored source message that it cites and that its session or another memory still holds, or a page that an earlier build freed; data root: \$S/a#[ERASED]#' \
 -e 's#eidnara-host workspace: run the same command again in a few seconds; the memory.s text is replaced in the store, and a file named by the cause may still hold it; an erase does not reach the stored history and prompt text of a session that was shown the memory, a stored source message that it cites and that its session or another memory still holds, or a page that an earlier build freed; data root: \$S/a#[ERASE-PENDING]#' \
 -e 's#eidnara-host workspace: the file holds this workspace.s memories and nothing of another; keep it as you keep the data root; data root: \$S/a#[EXPORTED]#' \
 -e 's#eidnara-host workspace: read; nothing was written; data root: \$S/a#[READ]#' \
 -e 's#\{"memories":([0-9]+),"kept_for_one_person":0,"state":"open"\}#{memories \1, open}#' \
 -e 's#"left_out":\{"hidden":0,"disputed":0,"stale":0,"erased":([0-9]+),"joined":0,"daemon_written":0\}#left_out: erased \1#' \
 -e 's#"checks":\[\{"id":"lifecycle.fences","status":"pass","reason":"healthy","remediation":null\},\{"id":"lifecycle.publication","status":"(pass|skip)","reason":"healthy","remediation":null\}#checks: fences pass, publication \1#' \
 -e 's#"checks":\[\{"id":"lifecycle.fences","status":"fail","reason":"wedged","remediation":"inspect_daemon_process"\},\{"id":"lifecycle.publication","status":"fail","reason":"wedged","remediation":"inspect_daemon_process"\}\]#checks: fences fail wedged, publication fail wedged#' \
 -e 's#\{"schema":"eidnara.daemon/v1",##' \
 -e 's#,"effects":null##' \
 -e 's#,"versions":\{"release":"0.1.0","proof":null,"daemon":("eidnara-host/0.1.0"|null),"wire":("[0-9a-f]{64}"|null),"context":"0.1.0","local_embeddings":"0.1.0","model_execution":"0.1.0"\}# [versions]#' \
 -e "s#host gateway --seed '\{\"workspace\":\"alpha\",\"existing_project\":false,\"write\":\{\"put\":\{\"name\":\"([a-z0-9]+)\",.*\}\}\}\}'#host gateway --seed '<the README.s put of one memory, name \1, into alpha>'#" \
 -e 's#   at: [0-9:]+$##' \
 -e '/^$/d' "$1"
