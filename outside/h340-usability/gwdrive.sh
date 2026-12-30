#!/bin/bash
# Drives one gateway: sends the first line of the input file (a Bind), then every later line with HANDLE replaced.
# usage: gwdrive.sh <data-root> <input-file> <stderr-file>
D=/data/tsw/tmp/h340.hfCemq; P=/data/tsw/checkout/packages/host-linux-x64-gnu
coproc GW { env -i PATH=/usr/bin:/bin HOME=$D/home XDG_CONFIG_HOME=$D/cfg XDG_DATA_HOME="$1" $P/payload/bin/eidnara-host gateway 2> "$3"; }
gwpid=$GW_PID; in=${GW[1]}; out=${GW[0]}
first=1; handle=
while IFS= read -r line; do
  if [ $first = 1 ]; then
    printf '%s\n' "$line" >&$in; IFS= read -r -t 70 ans <&$out; printf '%s\n' "$ans"
    handle=$(printf '%s' "$ans" | jq -r '.handle // empty'); first=0
  else
    printf '%s\n' "${line//HANDLE/$handle}" >&$in; IFS= read -r -t 20 ans <&$out; printf '%s\n' "$ans"
  fi
done < "$2"
eval "exec $in>&-"
wait $gwpid
