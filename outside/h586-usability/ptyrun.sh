#!/bin/bash
# ptyrun.sh OUT CMD KEY1 KEY2 ... : runs CMD under a pty of 180x50, sends each KEY (printf format) 3 s apart, prints the cleaned screen
out=$1; shift; cmd=$1; shift
( sleep 6; for k in "$@"; do printf "$k"; sleep 3; done; sleep 4 ) | timeout 120 script -qec "stty cols 180 rows 50; $cmd" "$out" > /dev/null 2>&1
sed 's/\x1b\[[0-9;?]*[a-zA-Z]//g' "$out" | tr -d '\r' | grep -v '^$' | awk '!seen[$0]++'
