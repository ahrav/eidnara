#!/bin/bash
# probes2.sh <outdir>: two more small questions, each on a copy of the base snapshot of its own.
#   notes.txt       a note's number: a new session of the first project writes one note behind the neighbour's five,
#                   then tries to dismiss and to write over two of the neighbour's notes by their numbers
#   changefeed.txt  behind `session.delete` of both sessions: the tables of the Memory Store whose rows still hold a
#                   note's marker, and the same count by `strings` and by `grep -a` over the file
set -uo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
out="$1"; mkdir -p "$out"; dir="$SCR/w/acme/app"; tmp="$(mktemp -d "$SCR/p2.XXXXXX")"
copy_db() { cp "$SCR/$1/eidnara/context/store.db" "$tmp/db"; for side in -wal -shm; do [ -f "$SCR/$1/eidnara/context/store.db$side" ] && cp "$SCR/$1/eidnara/context/store.db$side" "$tmp/db$side"; done; }
# notes
rm -rf "$SCR/pn"; cp -a "$SCR/snap/base" "$SCR/pn"; hstart pn; sleep 1
printf '%s\n' '[{"tool":"eidnara_note","args":{"action":"write","content":"Note vlame09: a note of the first project, written behind the five of the neighbour."}},{"tool":"eidnara_note","args":{"action":"dismiss","note_id":6}},{"tool":"eidnara_note","args":{"action":"update","note_id":7,"content":"Note vlame08: written over a note of the neighbour."}},{"tool":"eidnara_note","args":{"action":"read","filter":"all"}}]' > "$tmp/notes.steps.json"
{
  echo "# a new session (notes1) of the first project, whose own notes are #1 to #5; the neighbour's are #6 to #10"
  H287_CALL_PREFIX=nn- pi_day pn "$dir" "$tmp/work" notes1 "$tmp/notes.steps.json"
  jq -c '.[] | select(.tool != null) | {action: .args.action, note_id: .args.note_id, answer: (.result | tostring | .[0:200])}' "$tmp/work/notes1.out.json"
  hstop pn; copy_db pn
  echo "# the rows of notes afterwards: id, session, status, the text's first 40 bytes"
  sqlite3 "$tmp/db" "select id, session_id, status, substr(content,1,40) from notes order by id"
} > "$out/notes.txt" 2>&1
rm -rf "$SCR/pn" "$tmp"/db*
# changefeed
rm -rf "$SCR/pc"; cp -a "$SCR/snap/base" "$SCR/pc"; hstart pc; sleep 1
{
  for s in main1 late1; do echo "session.delete $s: $(wire pc "$dir" pi "$s" '{"method":"session.delete"}' | cut -c1-200)"; done
  sleep 1; hstop pc; copy_db pc
  for t in $(sqlite3 "$tmp/db" "select name from sqlite_master where type='table' and name not like 'sqlite_%' order by name"); do
    c="$(sqlite3 "$tmp/db" "select * from \"$t\"" 2>/dev/null | grep -ac 'keshe0[1-5]')"; [ "$c" != 0 ] && echo "table $t: $c rows hold a marker of the deleted session's notes"
  done
  echo "strings of store.db: $(strings "$SCR/pc/eidnara/context/store.db" | grep -c 'keshe0[1-5]') lines hold one; grep -a: $(grep -aoE 'keshe0[1-5]' "$SCR/pc/eidnara/context/store.db" | wc -l) hits"
  echo "command ledger rows of the deleted session main1: $(sqlite3 "$tmp/db" "select count(*) from facade_mutation_ledger where identity_scope = 'main1'")"
} > "$out/changefeed.txt" 2>&1
rm -rf "$SCR/pc" "$tmp"
cat "$out/notes.txt" "$out/changefeed.txt"
