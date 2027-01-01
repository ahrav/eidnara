#!/usr/bin/env bash
# seat h515 (after the gateway drivers of the seats h454 and h458): one gateway, one Bind, then Finds and Reads under its handle.
# usage: gw.sh '<the members of a Bind request, without request_id>' [find:<query> | read:<key>:<revision>]...
# Prints each line sent and each answer whole, the handle masked. The gateway's own lines (standard error) go to the file that GWLOG names.
. /data/tsw/tmp/h515.PBlvGe/env.sh
log="${GWLOG:-/dev/null}"
coproc GW { "$prog" gateway 2>>"$log"; }
n=0
send() {
  printf '%s\n' "$1" >&"${GW[1]}"
  local ans=""
  IFS= read -r -t 70 ans <&"${GW[0]}" || ans="(no answer: gateway ended or 70 s passed)"
  printf '> %s\n< %s\n' "$(printf '%s' "$1" | sed -E 's/"handle":"[0-9a-f]{8,}"/"handle":"H"/')" "$(printf '%s' "$ans" | sed -E 's/"handle":"[0-9a-f]{8,}"/"handle":"H"/')"
  last="$ans"
}
bind=$(jq -c -n --argjson b "$1" '{bind: ({request_id:"b-1"} + $b)}') || exit 9
shift
send "$bind"
h=$(printf '%s' "$last" | jq -r '.handle // empty' 2>/dev/null)
for op in "$@"; do
  n=$((n+1))
  case "$op" in
    find:*) q=${op#find:}; send "$(jq -c -n --arg h "$h" --arg q "$q" --arg id "f-$n" '{find:{request_id:$id,handle:$h,query:$q,sources:["memory"],limit:32,deadline_ms:5000}}')" ;;
    read:*) kr=${op#read:}; k=${kr%%:*}; r=${kr##*:}; send "$(jq -c -n --arg h "$h" --arg k "$k" --argjson r "$r" --arg id "r-$n" '{read:{request_id:$id,handle:$h,source:"memory",key:$k,revision:$r,deadline_ms:5000}}')" ;;
  esac
done
exec {GW[1]}>&-
wait "$GW_PID" 2>/dev/null; echo "gateway exit=$?"
