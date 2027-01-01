#!/usr/bin/env bash
# case 15: a host rule that needs no word of when an archive ends: behind a denied retire, end the source on each binding of that principal,
# and send the owed retires ahead of the first Find of each later binding
set -u
HERE=$(cd "$(dirname "$0")" && pwd); . "$HERE/../env.sh"; W="$S/case15"; rm -rf "$W"; mkdir -p "$W"; . "$HERE/../hostlib.sh"
WS=ws-c15-run${RUN:-1}; SRC='["memory","host_references"]'; OPS='["find","read","write","end"]'
gw_start A; gw_bind A "$WS" alice s-a "$SRC" "$OPS"
refer A docs/merger 1 1 '["quenningford merger plan","board"]'
host workspace archive --workspace "$WS" --operator op-1 2>&1 | head -1
retire A docs/merger 1; row 15 "retire under the archive: answer" "-" "$(printf '%s' "$ANS" | jq -c 'del(.request_id)')"
end_ A host_references; row 15 "end of host_references on alice's standing binding, under the archive: answer" "-" "$(printf '%s' "$ANS" | jq -c 'del(.request_id)')"
host workspace restore --workspace "$WS" --operator op-1 2>&1 | head -1
find A quenningford '["host_references"]'; row 15 "alice behind the restore, standing binding whose source the host ended" "$NREF" "expected 0; report $(printf '%s' "$ANS" | jq -c '.sources')"
gw_start A2; gw_bind A2 "$WS" alice s-a2 "$SRC" "$OPS"
retire A2 docs/merger 1; row 15 "the owed retire, first line of alice's next binding: answer" "-" "$(printf '%s' "$ANS" | jq -c 'del(.request_id)')"
find A2 quenningford '["host_references"]'; row 15 "alice's first Find on that binding" "$NREF" "expected 0"
gw_stop A; gw_stop A2
