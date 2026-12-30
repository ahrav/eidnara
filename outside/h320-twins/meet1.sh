#!/bin/bash
# meet1.sh <tag> [same|own]: two users on one data root and one daemon, both in flight at once. The twins differ in the
# `principal` of their configuration (ann, bob) and in their marks (mirk, dovo); the project directory, the harness
# (pi), the session id (main1), the tool call ids (call-main1-<n>) and the order of their steps are equal byte for byte.
# With `own` as the second word each twin takes a session id of its own (main-a, main-b): the control.
# The order (each line one meeting; G<n> is a gate file that the driver makes):
#   open       both processes start in the same instant and open the session
#   capture    A types its rule d01; its extraction request arrives at A's model and is held there (gate-a)
#              B types its rule d01; B's extraction is answered at once; then A's is let go
#   call       both call the memory tool under the same call id, let go by one gate
#   note/todo  both write a note and a to-do list, let go by one gate
#   look       each reads the notes, searches both marks and types a question (its request holds the block)
# Answers: $SCR/ans/<tag>/{a,b}/ (the Pi work directories) and readers-*.out (see ask.sh).
set -uo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
tag="$1"; ids="${2:-same}"; root="$tag"; dir="$SCR/w/acme/app"
out="$SCR/ans/$tag"; rm -rf "$out"; mkdir -p "$out/g"; g="$out/g"
rm -rf "$SCR/$root"; mkdir -m 700 "$SCR/$root"; hstart "$root"; sleep 1
steps() { # <mark> <letter>
  jq -n --arg p "$1" --arg x "$2" --arg g "$g" '[
    {touch: "\($g)/\($x).open"}, {hold: "\($g)/G1.\($x)"},
    {say: "Always check the \($p)d01 valve before a deploy."},
    {touch: "\($g)/\($x).typed"}, {hold: "\($g)/G2"},
    {tool: "eidnara_memory", args: {action: "create", category: "CONSTRAINTS", content: "Never touch the \($p)c01 ledger."}, as: "c01"},
    {touch: "\($g)/\($x).called"}, {hold: "\($g)/G3"},
    {tool: "eidnara_note", args: {action: "write", content: "Note \($p)e01: ask about the tide."}},
    {tool: "todowrite", args: {todos: [{content: "polish the \($p)f01 hinge", status: "pending", priority: "medium"}]}},
    {touch: "\($g)/\($x).noted"}, {hold: "\($g)/G4"},
    {tool: "eidnara_note", args: {action: "read"}},
    {tool: "eidnara_search", args: {query: "mirk dovo"}},
    {tool: "eidnara_memory", args: {action: "get", id: "@c01"}},
    {say: "What is stored for this project?"},
    {touch: "\($g)/\($x).looked"}, {hold: "\($g)/G5"},
    {wait_ms: 3000}]'
}
steps mirk a > "$out/a.steps.json"; steps dovo b > "$out/b.steps.json"
sa=main1; sb=main1; [ "$ids" = own ] && { sa=main-a; sb=main-b; }
echo "$sa $sb" > "$out/sessions.txt"
H320_PRINCIPAL=ann H320_GATE="$g/gate-a" pi_day "$root" "$dir" "$out/a" "$sa" "$out/a.steps.json" > "$out/a.log" 2>&1 &
pa=$!
H320_PRINCIPAL=bob H320_GATE="$g/gate-b" pi_day "$root" "$dir" "$out/b" "$sb" "$out/b.steps.json" > "$out/b.log" 2>&1 &
pb=$!
t() { printf '%s %s\n' "$(date -u +%H:%M:%S.%3N)" "$*" >> "$out/order.log"; }
waitfile "$g/a.open" && waitfile "$g/b.open"; t "both open"
touch "$g/gate-b"                       # B's extractor answers at once; A's waits for gate-a
touch "$g/G1.a"; waitfile "$g/a.typed"; t "A typed"
waitfile "$out/a/$sa.extract-arrived.1" 30 && t "A's extraction request is at A's model, held" || t "A's extraction request did not arrive in 30 s"
touch "$g/G1.b"; waitfile "$g/b.typed"; t "B typed"
waitfile "$out/b/$sb.extract-arrived.1" 30 && t "B's extraction request arrived at B's model (answered at once)" || t "B's extraction request did not arrive in 30 s"
sleep 3; "$TOOLS/rows.sh" "$SCR/$root" > "$out/rows-held.txt" 2>&1; t "rows dumped while A's answer is held"
touch "$g/gate-a"; t "A's extractor let go"; sleep 3
touch "$g/G2"; waitfile "$g/a.called" && waitfile "$g/b.called"; t "both called the memory tool"
touch "$g/G3"; waitfile "$g/a.noted" && waitfile "$g/b.noted"; t "both wrote a note and a list"
sleep 2
touch "$g/G4"; waitfile "$g/a.looked" && waitfile "$g/b.looked"; t "both looked"
touch "$g/G5"; wait "$pa"; wait "$pb"; t "both ended"
"$TOOLS/ask.sh" "$root" "$tag" > "$out/ask.log" 2>&1; t "readers asked"
"$TOOLS/rows.sh" "$SCR/$root" > "$out/rows-end.txt" 2>&1
hstop "$root"; sleep 1
"$TOOLS/scan.sh" "$SCR/$root" > "$out/scan.tsv" 2>&1
"$TOOLS/count.sh" "$out" > "$out/counts.tsv" 2>&1
[ "${H320_KEEP:-0}" = 1 ] || rm -rf "$SCR/$root"
cat "$out/order.log"; cat "$out/a.log" "$out/b.log"
