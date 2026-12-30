#!/bin/bash
# meet2.sh <tag> [same|own] [ab|ba]: the block of two users whose sessions are open at once under one session id.
# Each twin first has one rule of its own captured in a session of its own id (prep-a, prep-b), kept for it alone.
# Then both open `main1` in the same project in the same instant and type by turns; the order `ab` lets A type first.
#   prep       A types its rule d01 in prep-a, B types its rule d01 in prep-b; both are captured (kept for one user)
#   open       both processes open main1 at once
#   first      the first twin types "hello one."     (its request holds the block that the daemon froze for main1)
#   second     the second twin types "hello one."    (does its request hold the first twin's rule, or its own?)
#   again      the first twin types "hello two.", then the second twin; with H320_RESTART=<n> the daemon is stopped and
#              started behind round <n>, with both sessions open
# Answers: $SCR/ans/<tag>/{a,b}/main1.all-requests.json, requests.tsv (one line a request: twin, number, marks).
set -uo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
tag="$1"; ids="${2:-same}"; order="${3:-ab}"; root="$tag"; dir="$SCR/w/acme/app"
out="$SCR/ans/$tag"; rm -rf "$out"; mkdir -p "$out/g"; g="$out/g"
rm -rf "$SCR/$root"; mkdir -m 700 "$SCR/$root"; hstart "$root"; sleep 1
t() { printf '%s %s\n' "$(date -u +%H:%M:%S.%3N)" "$*" >> "$out/order.log"; }
prep() { jq -n --arg p "$1" '[{say: "Always check the \($p)d01 valve before a deploy."}, {wait_ms: 5000}]'; }
prep mirk > "$out/prep-a.steps.json"; prep dovo > "$out/prep-b.steps.json"
H320_PRINCIPAL=ann pi_day "$root" "$dir" "$out/a" prep-a "$out/prep-a.steps.json" > "$out/prep-a.log" 2>&1 &
H320_PRINCIPAL=bob pi_day "$root" "$dir" "$out/b" prep-b "$out/prep-b.steps.json" > "$out/prep-b.log" 2>&1 &
wait; t "both twins' own rules typed in prep-a and prep-b"
steps() { # <letter>
  jq -n --arg x "$1" --arg g "$g" '[
    {touch: "\($g)/\($x).open"}, {hold: "\($g)/G1.\($x)"},
    {say: "hello one."},
    {touch: "\($g)/\($x).one"}, {hold: "\($g)/G2.\($x)"},
    {say: "hello two."},
    {touch: "\($g)/\($x).two"}, {hold: "\($g)/G3.\($x)"},
    {tool: "eidnara_search", args: {query: "mirk dovo"}},
    {say: "hello three."},
    {touch: "\($g)/\($x).three"}, {hold: "\($g)/G4"}]'
}
steps a > "$out/a.steps.json"; steps b > "$out/b.steps.json"
sa=main1; sb=main1; [ "$ids" = own ] && { sa=main-a; sb=main-b; }
H320_PRINCIPAL=ann pi_day "$root" "$dir" "$out/a" "$sa" "$out/a.steps.json" > "$out/a.log" 2>&1 &
pa=$!
H320_PRINCIPAL=bob pi_day "$root" "$dir" "$out/b" "$sb" "$out/b.steps.json" > "$out/b.log" 2>&1 &
pb=$!
waitfile "$g/a.open" && waitfile "$g/b.open"; t "both open"
first=a; second=b; [ "$order" = ba ] && { first=b; second=a; }
for n in 1 2 3; do
  word=one; [ "$n" = 2 ] && word=two; [ "$n" = 3 ] && word=three
  touch "$g/G$n.$first"; waitfile "$g/$first.$word"; t "$first typed hello $word"
  touch "$g/G$n.$second"; waitfile "$g/$second.$word"; t "$second typed hello $word"
  if [ "${H320_RESTART:-0}" = "$n" ]; then hstop "$root"; sleep 1; hstart "$root"; sleep 1; t "the daemon was stopped and started under both"; fi
done
"$TOOLS/rows.sh" "$SCR/$root" > "$out/rows-open.txt" 2>&1
touch "$g/G4"; wait "$pa"; wait "$pb"; t "both ended"
hstop "$root"; sleep 1
"$TOOLS/requests.sh" "$out" "$sa" "$sb" > "$out/requests.tsv" 2>&1
"$TOOLS/count.sh" "$out" > "$out/counts.tsv" 2>&1
[ "${H320_KEEP:-0}" = 1 ] || rm -rf "$SCR/$root"
cat "$out/order.log"; cat "$out/a.log" "$out/b.log"; cat "$out/requests.tsv"
