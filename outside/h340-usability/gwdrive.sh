#!/bin/bash
# Drives one `eidnara-host gateway`: sends the first line of the input file (a Bind), then every later line with
# HANDLE replaced by the handle that Bind answered and WORKID by the `work_id` of the last `work` answer.
# A line `#sleep <seconds>` waits; any other line that begins with `#` is passed over.
# usage: gwdrive.sh <data root> <input file> <file for the gateway's log>
# The program and its environment: H340_HOST names `eidnara-host`, H340_SCRATCH the directory of `home` and `cfg`.
D=${H340_SCRATCH:-/data/tsw/tmp/h340.hfCemq}
HOST=${H340_HOST:-/data/tsw/checkout/packages/host-linux-x64-gnu/payload/bin/eidnara-host}
coproc GW { env -i PATH=/usr/bin:/bin HOME=$D/home XDG_CONFIG_HOME=$D/cfg XDG_DATA_HOME="$1" "$HOST" gateway 2> "$3"; }
gwpid=$GW_PID; in=${GW[1]}; out=${GW[0]}
first=1; handle=; workid=none
while IFS= read -r line; do
  case "$line" in
    "#sleep "*) sleep "${line#\#sleep }"; continue ;;
    "#"*|"") continue ;;
  esac
  if [ $first = 1 ]; then
    printf '%s\n' "$line" >&$in; IFS= read -r -t 70 ans <&$out; printf '%s\n' "$ans"
    handle=$(printf '%s' "$ans" | jq -r '.handle // empty'); first=0
  else
    line=${line//HANDLE/$handle}; line=${line//WORKID/$workid}
    t0=$(date +%s%3N); printf '%s\n' "$line" >&$in; IFS= read -r -t 20 ans <&$out
    printf '%s  (%s ms)\n' "$ans" "$(( $(date +%s%3N) - t0 ))"
    w=$(printf '%s' "$ans" | jq -r '.work_id // empty' 2>/dev/null); [ -n "$w" ] && workid=$w
  fi
done < "$2"
eval "exec $in>&-"
wait $gwpid
