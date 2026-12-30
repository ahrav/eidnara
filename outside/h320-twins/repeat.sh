#!/bin/bash
# repeat.sh <n>: the three meetings behind the findings, each <n> times on a data root of its own, one line of facts
# a run, into $SCR/ans/repeat/facts.tsv.
#   note  A writes a note, B writes one under the same session and call id, both read
#   del   A's typed rule waits at A's model, B deletes the session of the same id, A types a second rule
#   m1    both open at once; capture, the memory tool under one call id, a note and a list let go by one gate
set -uo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
n="$1"; out="$SCR/ans/repeat"; mkdir -p "$out"; facts="$out/facts.tsv"
printf 'run\tfacts\n' > "$facts"
first() { jq -r "[.[] | select(.tool == \"$2\")][$3].result | tostring | .[0:${4:-80}]" "$1" | tr '\n\t' '  '; }
for i in $(seq 1 "$n"); do
  tag="rnote$i"
  H320_ASK=0 H320_KEEP=1 "$TOOLS/duo.sh" "$tag" "$TOOLS/meetings/note.a.json" "$TOOLS/meetings/note.b.json" "$TOOLS/meetings/note.sched" > /dev/null 2>&1
  a="$SCR/ans/$tag/a/main1.out.json"; b="$SCR/ans/$tag/b/main1.out.json"
  printf '%s\tA write: %s | B write: %s | B read holds mirke01: %s | notes rows: %s\n' "$tag" "$(first "$a" eidnara_note 0)" "$(first "$b" eidnara_note 0)" "$(first "$b" eidnara_note 1 400 | grep -c mirke01)" "$(sqlite3 "file:$SCR/$tag/eidnara/context/store.db?mode=ro" "select group_concat(id || ':' || substr(content, 6, 7), ' ') from notes")" >> "$facts"
  rm -rf "$SCR/$tag"
  tag="rdel$i"
  H320_HELD=a "$TOOLS/duo.sh" "$tag" "$TOOLS/meetings/delete.a.json" "$TOOLS/meetings/delete.b.json" "$TOOLS/meetings/delete.sched" > /dev/null 2>&1
  o="$SCR/ans/$tag"
  printf '%s\t%s | marks that A is served under version 2 afterwards: %s | extraction requests at A: %s | A notices: %s\n' "$tag" "$(grep -o 'deleted_rows[^}]*' "$o/wire.log" | head -1)" "$(grep -aoE 'mirkd0[0-9]' "$o/readers-a-gw-v2.out" | sort -u | tr '\n' ' ')" "$(jq 'length' "$o/a/main1.extract-requests.json")" "$(jq '.[-1].notices | length' "$o/a/main1.out.json")" >> "$facts"
  tag="rm$i"
  "$TOOLS/meet1.sh" "$tag" same > /dev/null 2>&1
  o="$SCR/ans/$tag"
  printf '%s\tB extraction requests: %s | A memory tool: %s | B memory tool: %s | A note: %s | B note: %s | A read: %s | B read: %s | B marks in the requests of A: %s | A marks in the requests of B: %s\n' "$tag" "$(jq 'length' "$o/b/main1.extract-requests.json")" "$(first "$o/a/main1.out.json" eidnara_memory 0 44)" "$(first "$o/b/main1.out.json" eidnara_memory 0 60)" "$(first "$o/a/main1.out.json" eidnara_note 0 30)" "$(first "$o/b/main1.out.json" eidnara_note 0 30)" "$(first "$o/a/main1.out.json" eidnara_note 1 400 | grep -aoE '(mirk|dovo)e01' | tr '\n' ' ')" "$(first "$o/b/main1.out.json" eidnara_note 1 400 | grep -aoE '(mirk|dovo)e01' | tr '\n' ' ')" "$(grep -aoE 'dovo[a-z][0-9]{2}' "$o/a/main1.all-requests.json" | sort -u | tr '\n' ' ')" "$(grep -aoE 'mirk[a-z][0-9]{2}' "$o/b/main1.all-requests.json" | sort -u | tr '\n' ' ')" >> "$facts"
done
cat "$facts"
