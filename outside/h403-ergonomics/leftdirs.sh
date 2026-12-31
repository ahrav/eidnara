#!/bin/sh
# Seat h403: how many private directories of the product's extraction (`eidnara-capture-*`) stand in the temporary
# directory before and behind a cell: one that ends its server by SIGTERM, one that ends it by SIGINT, and three
# runs of `opencode run`. The count reads the temporary directory with a filter for that one prefix.
#   S=<scratch> RUNS=<dir> outside/h403-ergonomics/leftdirs.sh <base-port>
set -u
port=$1
here=outside/h403-ergonomics
log=$RUNS/leftdirs.txt
count() { find "$TMPDIR" -maxdepth 1 -type d -name 'eidnara-capture-*' | wc -l; }
say() { printf '%s %s\n' "$(date -u +%H:%M:%S)" "$*" >> "$log"; }
say "directories before: $(count)"
PH=3000 $here/oc-cell.sh X stats "$port" -endterm > /dev/null 2>&1
say "behind a server that made two extractions and was ended by SIGTERM: $(count)"
ENDSIG=INT PH=3000 $here/oc-cell.sh X stats $((port + 30)) -endint > /dev/null 2>&1
say "behind a server that made two extractions and was ended by SIGINT: $(count)"
N=3 TURNMS=6000 WAIT=5 $here/oc-oneshot.sh $((port + 60)) -leftdirs > /dev/null 2>&1
say "behind three runs of opencode run (two extractions inside them) and one server ended by SIGTERM: $(count)"
