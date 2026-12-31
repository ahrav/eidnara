#!/bin/bash
# Prints "call<TAB>path" for every quoted absolute path of a strace file, with the rig's directories named.
S=/data/tsw/tmp/h397.pwuEH0
sed -E 's/^[0-9]+ +//' "$1" | grep -E '^[a-z_0-9]+\(' | awk -F'(' '{call=$1; rest=$0; while (match(rest, /"\/[^"]*"/)) { p=substr(rest, RSTART+1, RLENGTH-2); print call "\t" p; rest=substr(rest, RSTART+RLENGTH) } }' | sed -E "s|$S/sx/d|<DATA>|; s|$S/sx/c|<CONFIG>|; s|$S/home|<HOME>|; s|$S/tipbuild|<PAYLOAD>|; s|$S/proj|<PROJECT-PARENT>|; s|$S|<SCRATCH>|"
