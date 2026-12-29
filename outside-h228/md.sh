#!/bin/bash
# h228: project directories in pairs through the surfaces of the release build. usage: md.sh <label> <X> <Y>
# X and Y are spellings of directories that stand; a sentence is stored under X and asked for under Y.
source /data/tsw/tmp/h228.Oz1fgm/lib.sh
label=$1; X=$2; Y=$3
row() { printf '%s\tdirectory\t%s\t%s\t%s\n' "$label" "$1" "$2" "$3"; }
u=$(printf '%s' "$label" | tr 'A-Z' 'a-z' | tr -cd 'a-z0-9' | head -c 12)
w1="qd${u}onelume"; w2="qd${u}twolume"; w3="qd${u}threelume"
s1=$(seed_put a "ws-d-$u" n1 "the $w1 bridge is closed at night" "$X" 2>&1); k1=$(printf '%s' "$s1" | jq -r '.object_id // empty' 2>/dev/null)
s2=$(seed_put a "ws-d-$u" n2 "the $w2 bridge is open at noon" "$X" 2>&1)
row seed-X "$( [ -n "$k1" ] && echo stored || echo refused )" "$(printf '%s' "$s1" | head -c 200 | tr '\n' '|')"
s3=$(seed_put a "ws-d-$u" n1 "the $w3 bridge is closed in winter" "$Y" 2>&1); k3=$(printf '%s' "$s3" | jq -r '.object_id // empty' 2>/dev/null)
if [ -n "$k3" ] && [ "$k3" != "$k1" ]; then c=two; elif [ -n "$k3" ]; then c=one; else case "$s3" in *operation_key_reused*) c=one;; *) c="refused";; esac; fi
row seed-Y "$c" "$(printf '%s' "$s3" | head -c 200 | tr '\n' '|')"
[ -z "$k1" ] && k1=mem_00000000000000000000000000000000
for v in '[1]' '[1,2]'; do
  sv=$( [ "$v" = '[1]' ] && echo bind-v1 || echo bind-v2 )
  gw_open a; b=$(gw "$(bind_line "$v" "ws-other-$u" p-1 s-1 "$Y")"); h=$(printf '%s' "$b" | jq -r '.handle // empty')
  if [ -z "$h" ]; then row "$sv" "refused:$(printf '%s' "$b" | jq -r '.refusal // "?"')" "$b"; gw_close; continue; fi
  f=$(gw "$(find_line "$h" "$w1")"); r=$(gw "$(read_line "$h" "$k1" 1)"); gw_close
  n=$(printf '%s' "$f" | jq '[.results[]?]|length'); o=$(printf '%s' "$r" | jq -r '.outcome // .refusal')
  row "$sv" "$( [ "$n" -gt 0 ] && echo one || echo two )" "find=$n read=$o"
done
gw_open a
b=$(gw "$(jq -cn --arg d "$X" '{bind:{request_id:"b",versions:[1,2],workspace:"ws-r",principal:"p-1",host_session:"s-1",sources:["memory","other"],operations:["find","read","reach"],directory:$d,existing_project:true}}')"); h=$(printf '%s' "$b" | jq -r '.handle // empty')
if [ -n "$h" ]; then
  rc=$(gw "$(jq -cn --arg h "$h" --arg d "$Y" '{reach:{request_id:"h",handle:$h,sources:[{source:"other",workspace:"ws-r2",directory:$d,existing_project:true}]}}')")
  o=$(printf '%s' "$rc" | jq -r '.outcome // ("refused:" + .refusal)')
  row reach-v2 "$(case "$o" in reached) echo two;; refused:malformed_request) echo one;; *) echo "$o";; esac)" "reach=$o"
else row reach-v2 "bind-refused:$(printf '%s' "$b" | jq -r '.refusal // "?"')" "$b"; fi
gw_close
t=$(tool_find a "$(tool_bind "ws-tool-$u" me tools-1 "$Y")" "$w1")
n=$(printf '%s' "$t" | sed -n 's/^TOOL exit=\([0-9]*\) answer=\(.*\)$/\2/p' | jq '[.results[]?]|length' 2>/dev/null)
row tool "$( [ "${n:-x}" = x ] && echo "no-answer" || { [ "$n" -gt 0 ] && echo one || echo two; } )" "$(printf '%s' "$t" | head -1 | head -c 160) $(printf '%s' "$t" | sed -n 2p | head -c 200)"
p=$(probe b '[1]' "ws-x" p-1 s-1 "$w1" "$X"); row "other-root-X" "$(case "$p" in *'"results":[]'*) echo two;; *'"results":["'*) echo one;; *) echo refused;; esac)" "$(printf '%s' "$p" | head -c 160)"
e=$(host a workspace erase-record --workspace any --directory "$Y" --key "$k1" --operator op 2>&1); es=$?
gw_open a; b=$(gw "$(bind_line '[1]' "ws-x" p-1 s-1 "$X")"); h=$(printf '%s' "$b" | jq -r '.handle // empty'); r=$(gw "$(read_line "$h" "$k1" 1)"); gw_close
o=$(printf '%s' "$r" | jq -r '.outcome // .refusal')
row erase-under-Y "$( [ "$o" = content ] && echo two || echo "one(X's record $o)")" "exit=$es $(printf '%s' "$e" | head -c 230 | tr '\n' '|')"
d=$(host a workspace delete-memory --workspace any --directory "$Y" --operator op 2>&1); ds=$?
p=$(probe a '[1]' "ws-x" p-1 s-1 "$w2" "$X")
row delete-under-Y "$(case "$p" in *'"results":["'*) echo two;; *) echo "one(X's sentence gone)";; esac)" "exit=$ds $(printf '%s' "$d" | head -c 260 | tr '\n' '|') ; X finds: $(printf '%s' "$p" | sed 's/.*FIND //' | head -c 120)"
