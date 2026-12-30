#!/bin/bash
# Seat h303: the state that the README's waits speak of, for the fourth pair. bash waitstate.sh <label>
S=/data/tsw/tmp/h303.0aRkP9
cd $S/rig
H5=9d15c4cf711dae4850b02389e7208d666ce52d5bcd191f72dc63914ac488f9f0
H19=96812a79e0c145833150133a9fd958db364fdcba887e1dc694daa6902eb8a3ee
H25=7b4d2b5936d483db9d3d94d46b150b05fe0ed3a63bfd8f54756b0d9c6e794ed9
echo "[$1] $(date -u +%T) host clock"
echo "p4 artifact files: $(find $S/p4/.local/share/eidnara/context/kernel/artifacts -type f | wc -l); o4: $(find $S/o4/.local/share/eidnara/context/kernel/artifacts -type f | wc -l)"
echo "p4 digest rows of the erased sentence 5: $(/usr/bin/bun tables.ts p4 kernel $H5 | tail -n 1 | cut -d';' -f1 | sed 's/total rows that hold [0-9a-f]*: //')"
echo "p4 digest rows of the dropped sentence 19: $(/usr/bin/bun tables.ts p4 kernel $H19 | tail -n 1 | cut -d';' -f1 | sed 's/total rows that hold [0-9a-f]*: //'); its file: $(ls $S/p4/.local/share/eidnara/context/kernel/artifacts/objects/96/812a79e0c145833150133a9fd958db364fdcba887e1dc694daa6902eb8a3ee 2>/dev/null | wc -l)"
echo "o4 digest rows of the erased sentence 25: $(/usr/bin/bun tables.ts o4 kernel $H25 | tail -n 1 | cut -d';' -f1 | sed 's/total rows that hold [0-9a-f]*: //')"
echo "o4 waiting (memory_capture_jobs rows that hold qvx39zed / qvx40zed): $(/usr/bin/bun tables.ts o4 memory qvx39zed | grep -c memory_capture) / $(/usr/bin/bun tables.ts o4 memory qvx40zed | grep -c memory_capture); store rows 39: $(/usr/bin/bun tables.ts o4 memory qvx39zed | tail -n 1 | cut -d';' -f1 | sed 's/total rows that hold [a-z0-9]*: //')"
