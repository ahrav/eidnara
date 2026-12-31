#!/bin/bash
# h415 rig: the person's acts of the walk "listed late": edit-late.sh U N list|rmsession|erase|scan
S=/data/tsw/tmp/h415.82gIwn
U=$1; N=$2; ACT=$3
case "$ACT" in
  list)
    $S/rig/userfile2.sh $U '"retention": { "transient_tools": ["bash"] }, "source_capture": { "enabled": true },' ''
    echo "the list written at $(date -u +%H:%M:%S) UTC" ;;
  rmsession)
    F=$(grep -a -m1 'PI-OPEN session=' $S/run/$U$N.out | sed 's/.* file=//')
    rm -v "$F" ;;
  erase)
    ID=$(grep -a 'Eidnara Memory' $S/run/$U$N.out | tail -1 | sed 's/\\n/\n/g' | grep -B1 'Tool failure recorded' | grep -o 'mem_[0-9a-f]*' | head -1)
    echo "the id of the failed command's memory, from the list: ${ID:-none}"
    [ -n "$ID" ] && $S/inst/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host workspace erase-record --workspace any --directory $S/$U/w --key "$ID" --operator me; echo "exit status $?" ;;
  scan)
    for T in "zq${U}${N}b" "zq${U}${N}f" "zq${U}${N}r"; do
      files=$(grep -rlaF -- "$T" $S/$U/d/eidnara $S/$U/d/.eidnara-coordination 2>/dev/null | sed "s|$S/$U/d/eidnara/context/||; s|kernel/artifacts/objects/.*|ARTIFACT|" | sort | uniq -c | tr '\n' ' ')
      rows=$(cd $S/src/packages/e2e-tests && bun $S/rig/rows.ts $S/$U/d/eidnara "$T" 2>/dev/null | sed 's|context/||' | tr '\n' ';')
      echo "COUNT $T files: ${files:-none} | rows: $rows"
    done ;;
esac
