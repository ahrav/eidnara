#!/bin/bash
# h228: workspace ids in pairs through the surfaces of the release build. usage: mw.sh <label> <X> <Y>
# rows: pair <tab> kind <tab> surface <tab> cell <tab> detail
source /data/tsw/tmp/h228.Oz1fgm/lib.sh
label=$1; X=$2; Y=$3
row() { printf '%s\tworkspace\t%s\t%s\t%s\n' "$label" "$1" "$2" "$3"; }
u=$(printf '%s' "$label" | tr 'A-Z' 'a-z' | tr -cd 'a-z0-9' | head -c 12)
w1="qv${u}onelume"; w2="qv${u}twolume"; w3="qv${u}threelume"
# seed under X: two sentences; then the same name under Y
s1=$(seed_put a "$X" n1 "the $w1 gate is painted green" 2>&1); k1=$(printf '%s' "$s1" | jq -r '.object_id // empty' 2>/dev/null)
s2=$(seed_put a "$X" n2 "the $w2 gate is painted blue" 2>&1)
row seed-X "$( [ -n "$k1" ] && echo stored || echo refused )" "$(printf '%s' "$s1" | head -c 200 | tr '\n' '|')"
s3=$(seed_put a "$Y" n1 "the $w3 gate is painted red" 2>&1); k3=$(printf '%s' "$s3" | jq -r '.object_id // empty' 2>/dev/null)
if [ -n "$k3" ] && [ "$k3" != "$k1" ]; then c=two; elif [ -n "$k3" ]; then c=one; else case "$s3" in *operation_key_reused*) c=one;; *) c=refused;; esac; fi
row seed-Y "$c" "$(printf '%s' "$s3" | head -c 200 | tr '\n' '|')"
[ -z "$k1" ] && k1=mem_00000000000000000000000000000000
for v in '[1]' '[1,2]'; do
  sv=$( [ "$v" = '[1]' ] && echo bind-v1 || echo bind-v2 )
  gw_open a; b=$(gw "$(bind_line "$v" "$Y" p-1 s-1)"); h=$(printf '%s' "$b" | jq -r '.handle // empty')
  if [ -z "$h" ]; then row "$sv" "refused:$(printf '%s' "$b" | jq -r '.refusal // "?"')" "$b"; gw_close; continue; fi
  f=$(gw "$(find_line "$h" "$w1")"); r=$(gw "$(read_line "$h" "$k1" 1)"); gw_close
  n=$(printf '%s' "$f" | jq '[.results[]?]|length'); o=$(printf '%s' "$r" | jq -r '.outcome // .refusal')
  echoed=$(printf '%s' "$b" | jq -j '.scope.workspace' | xxd -p | tr -d '\n'); sent=$(printf '%s' "$Y" | xxd -p | tr -d '\n')
  row "$sv" "$( [ "$n" -gt 0 ] && echo one || echo two )" "find=$n read=$o scope_echo=$( [ "$echoed" = "$sent" ] && echo same-bytes || echo CHANGED:$echoed )"
done
# reach under version 2: Bind names X, one alias reaches Y
gw_open a
b=$(gw "$(jq -cn --arg w "$X" '{bind:{request_id:"b",versions:[1,2],workspace:$w,principal:"p-1",host_session:"s-1",sources:["memory","other"],operations:["find","read","reach"]}}')"); h=$(printf '%s' "$b" | jq -r '.handle // empty')
if [ -n "$h" ]; then
  rc=$(gw "$(jq -cn --arg h "$h" --arg w "$Y" '{reach:{request_id:"h",handle:$h,sources:[{source:"other",workspace:$w}]}}')")
  o=$(printf '%s' "$rc" | jq -r '.outcome // ("refused:" + .refusal)')
  if [ "$o" = reached ]; then f=$(gw "$(jq -cn --arg h "$h" --arg q "$w1 $w3" '{find:{request_id:"f",handle:$h,query:$q,sources:["other"],limit:8,deadline_ms:5000}}')"); row reach-v2 "two" "reach=reached; alias finds $(printf '%s' "$f" | jq -c '[.results[]?.key]') (X's key $k1, Y's key $k3)"; else row reach-v2 "$( [ "$o" = refused:malformed_request ] && echo one || echo "$o")" "reach=$o"; fi
else row reach-v2 "bind-refused" "$b"; fi
gw_close
t=$(tool_find a "$(tool_bind "$Y" me tools-1)" "$w1")
n=$(printf '%s' "$t" | sed -n 's/^TOOL exit=\([0-9]*\) answer=\(.*\)$/\2/p' | jq '[.results[]?]|length' 2>/dev/null)
row tool "$( [ "${n:-x}" = x ] && echo "no-answer" || { [ "$n" -gt 0 ] && echo one || echo two; } )" "$(printf '%s' "$t" | head -1 | head -c 160) $(printf '%s' "$t" | sed -n 2p | head -c 220)"
# cross-root: the other organization's daemon, both names
for n2 in X Y; do nm=$X; [ $n2 = Y ] && nm=$Y; p=$(probe b '[1]' "$nm" p-1 s-1 "$w1"); row "other-root-$n2" "$(case "$p" in *'"results":[]'*) echo two;; *'"results":["'*) echo one;; *) echo refused;; esac)" "$(printf '%s' "$p" | head -c 160)"; done
# erase one record of X under Y's name
e=$(host a workspace erase-record --workspace "$Y" --key "$k1" --operator op 2>&1); es=$?
gw_open a; b=$(gw "$(bind_line '[1]' "$X" p-1 s-1)"); h=$(printf '%s' "$b" | jq -r '.handle // empty'); r=$(gw "$(read_line "$h" "$k1" 1)"); gw_close
o=$(printf '%s' "$r" | jq -r '.outcome // .refusal')
row erase-under-Y "$( [ "$o" = content ] && echo two || echo "one(X's record $o)")" "exit=$es $(printf '%s' "$e" | head -c 230 | tr '\n' '|')"
# delete the workspace's memory under Y's name
d=$(host a workspace delete-memory --workspace "$Y" --operator op 2>&1); ds=$?
p=$(probe a '[1]' "$X" p-1 s-1 "$w2")
row delete-under-Y "$(case "$p" in *'"results":["'*) echo two;; *) echo "one(X's sentence gone)";; esac)" "exit=$ds $(printf '%s' "$d" | head -c 200 | tr '\n' '|') ; X finds: $(printf '%s' "$p" | sed 's/.*FIND //' | head -c 120)"
