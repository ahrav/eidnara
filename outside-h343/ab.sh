#!/bin/bash
# h343: does the time from an erase's first call to its done tell the acting holder whether a twin stands?
# usage: ab.sh <arm: twin|none|same> <trial number>     one trial, a data root of its own
. "$(dirname "$0")/lib.sh"
arm="$1"; n="$2"
case_begin "ab-$arm-$n" > /dev/null
put ws-a twin > /dev/null; A=$OID
want=2
if [ "$arm" = twin ]; then put ws-b twin > /dev/null; want=4; fi
if [ "$arm" = same ]; then put ws-a second > /dev/null; want=4; fi
wait_published $want > /dev/null
# a wait of 0 to 5 s, so that the erase begins at any phase of the publisher's slice
sleep "$(awk -v s="$RANDOM" 'BEGIN { printf "%.2f", (s % 500) / 100 }')"
t0=$(date +%s.%N); calls=0; first=""
while :; do
  out=$(host workspace erase-record --workspace ws-a --key "$A" --operator h343 2>/dev/null); calls=$((calls+1))
  [ -z "$first" ] && first="$out" && t1=$(date +%s.%N)
  case "$out" in *'"state":"done"'*) break;; esac
  [ $calls -gt 2000 ] && break
  sleep 0.05
done
t2=$(date +%s.%N)
printf '%s %s first_call_s=%.4f done_s=%.3f calls=%d first=%s last=%s\n' "$arm" "$n" "$(echo "$t1 - $t0" | bc)" "$(echo "$t2 - $t0" | bc)" "$calls" "$first" "$out" >> "$S/log/ab.results"
case_end > /dev/null
