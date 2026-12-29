#!/bin/bash
# h228: principals in pairs through the surfaces of the release build. usage: mp.sh <label> <X> <Y>
source /data/tsw/tmp/h228.Oz1fgm/lib.sh
label=$1; X=$2; Y=$3
row() { printf '%s\tprincipal\t%s\t%s\t%s\n' "$label" "$1" "$2" "$3"; }
u=$(printf '%s' "$label" | tr 'A-Z' 'a-z' | tr -cd 'a-z0-9' | head -c 12)
W="pw2-$u"; w1="qp${u}onelume"; w3="qp${u}threelume"
s1=$(seed_put a "$W" n1 "the $w1 ledger closes on friday" "" "$X" true 2>&1); k1=$(printf '%s' "$s1" | jq -r '.object_id // empty' 2>/dev/null)
row seed-author-X "$( [ -n "$k1" ] && echo stored || echo refused )" "$(printf '%s' "$s1" | head -c 200 | tr '\n' '|')"
s3=$(seed_put a "$W" n1 "the $w3 ledger closes on monday" "" "$Y" true 2>&1); k3=$(printf '%s' "$s3" | jq -r '.object_id // empty' 2>/dev/null)
if [ -n "$k3" ] && [ "$k3" != "$k1" ]; then c=two; elif [ -n "$k3" ]; then c=one; else case "$s3" in *operation_key_reused*) c=one;; *) c=refused;; esac; fi
row seed-author-Y "$c" "$(printf '%s' "$s3" | head -c 200 | tr '\n' '|')"
[ -z "$k1" ] && k1=mem_00000000000000000000000000000000
for v in '[1]' '[1,2]'; do
  sv=$( [ "$v" = '[1]' ] && echo bind-v1 || echo bind-v2 )
  gw_open a; b=$(gw "$(bind_line "$v" "$W" "$Y" s-1)"); h=$(printf '%s' "$b" | jq -r '.handle // empty')
  if [ -z "$h" ]; then row "$sv" "refused:$(printf '%s' "$b" | jq -r '.refusal // "?"')" "$b"; gw_close; continue; fi
  f=$(gw "$(find_line "$h" "$w1")"); r=$(gw "$(read_line "$h" "$k1" 1)"); gw_close
  n=$(printf '%s' "$f" | jq '[.results[]?]|length'); o=$(printf '%s' "$r" | jq -r '.outcome // .refusal')
  echoed=$(printf '%s' "$b" | jq -j '.scope.principal' | xxd -p | tr -d '\n'); sent=$(printf '%s' "$Y" | xxd -p | tr -d '\n')
  au=$(printf '%s' "$r" | jq -j '.provenance.author // empty' | xxd -p | tr -d '\n'); xs=$(printf '%s' "$X" | xxd -p | tr -d '\n')
  if [ "$sv" = bind-v1 ]; then cell="none(v1 names no principal: find=$n)"; else cell=$( [ "$n" -gt 0 ] && echo one || echo two ); fi
  row "$sv" "$cell" "find=$n read=$o scope_echo=$( [ "$echoed" = "$sent" ] && echo same-bytes || echo CHANGED:$echoed ) author=$( [ -z "$au" ] && echo none || { [ "$au" = "$xs" ] && echo X-bytes || echo OTHER:$au; } )"
done
bindobj=$(jq -cn --arg w "$W" --arg p "$Y" '{request_id:"launch",versions:[1,2],workspace:$w,principal:$p,host_session:"tools-1",sources:["memory"],operations:["find","read"]}')
t=$(tool_find a "$bindobj" "$w1")
n=$(printf '%s' "$t" | sed -n 's/^TOOL exit=\([0-9]*\) answer=\(.*\)$/\2/p' | jq '[.results[]?]|length' 2>/dev/null)
row tool-v2 "$( [ "${n:-x}" = x ] && echo "no-answer" || { [ "$n" -gt 0 ] && echo one || echo two; } )" "$(printf '%s' "$t" | head -1 | head -c 160) $(printf '%s' "$t" | sed -n 2p | head -c 200)"
p=$(probe b '[1,2]' "$W" "$X" s-1 "$w1"); row "other-root-X" "$(case "$p" in *'"results":[]'*) echo two;; *'"results":["'*) echo one;; *) echo refused;; esac)" "$(printf '%s' "$p" | head -c 160)"
# the commands name no principal: erase X's own record by its key under the workspace, then delete the workspace's memory
e=$(host a workspace erase-record --workspace "$W" --key "$k1" --operator op 2>&1); es=$?
p=$(probe a '[1,2]' "$W" "$X" s-1 "$w1")
row erase-no-principal "$(case "$p" in *'"results":["'*) echo "not-reached";; *) echo "erased";; esac)" "exit=$es $(printf '%s' "$e" | head -c 160 | tr '\n' '|')"
d=$(host a workspace delete-memory --workspace "$W" --operator op 2>&1); ds=$?
p=$(probe a '[1,2]' "$W" "$X" s-1 "$w1"); p3=$(probe a '[1,2]' "$W" "$Y" s-1 "$w3")
row delete-workspace "X:$(case "$p" in *'"results":["'*) echo kept;; *) echo gone;; esac) Y:$(case "$p3" in *'"results":["'*) echo kept;; *'BIND {'*) echo unbound;; *) echo gone;; esac)" "exit=$ds $(printf '%s' "$d" | head -c 160 | tr '\n' '|')"
