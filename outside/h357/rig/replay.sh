#!/bin/bash
# replay.sh: the records of the slips table that changed another workspace or read as done for nothing, typed again with
# the prototype's eidnara-host (the seat's branch) against the same daemons, which run the default branch's build (seat h357).
S=/data/tsw/tmp/h357.yZYnu0; cd $S
export EH=/data/tsw/checkout/target/release/eidnara-host LOG=$S/out/replay.log
: > $LOG
t() { rig/t.sh "$@"; }
rig/reset.sh > /dev/null
t R00-right-show a 'the count of the workspace alpha (typed right)' 'host workspace show --workspace alpha; host workspace show --workspace alpha --directory $P/alpha'
t R01-right-archive-restore a 'archive and restore the workspace alpha (typed right)' 'host workspace archive --workspace alpha --operator op-1; host workspace restore --workspace alpha --operator op-1'
t RC01 a 'archive the project beta; the id changed in the line from history, the directory left as it was' 'host workspace archive --workspace beta --directory $P/alpha --operator op-1'
rig/reset.sh > /dev/null
t RC02 a 'delete the memory of alpha; the directory of the neighbour pasted' 'host workspace delete-memory --workspace alpha --directory $P/beta --operator op-1'
rig/reset.sh > /dev/null
t RK02 a 'delete the memory of the project alpha by the link alpha-current, which points at the neighbour'"'"'s folder' 'host workspace delete-memory --workspace alpha --directory $P/alpha-current --operator op-1'
rig/reset.sh > /dev/null
t RB01 a 'archive the memory of the project at $P/alpha; the README'"'"'s first form, with no --directory' 'host workspace archive --workspace alpha --operator op-1'
rig/reset.sh > /dev/null
t RB02 a 'delete the memory of the project at $P/alpha; the first form, with no --directory' 'host workspace delete-memory --workspace alpha --operator op-1'
rig/reset.sh > /dev/null
t RG01 b 'the count of the workspace alpha of root a; the shell is the one of root b' 'host workspace show --workspace alpha'
t RG02 b 'archive the workspace alpha of root a; the shell is the one of root b' 'host workspace archive --workspace alpha --operator op-1'
rig/reset.sh > /dev/null
t RG10 none 'archive the workspace alpha of root a; XDG_DATA_HOME not set' 'host workspace archive --workspace alpha --operator op-1'
rig/reset.sh > /dev/null
t RG11 none 'delete the memory of the project at $P/alpha in root a; XDG_DATA_HOME not set' 'host workspace delete-memory --workspace alpha --directory $P/alpha --operator op-1'
rig/reset.sh > /dev/null
# RA02 and RD02 need an id and a folder on which no archive stands: restore both before a second run.
t RA02 a 'archive the workspace alpha; two letters swapped (an id never used before)' 'host workspace archive --workspace alhpa-r --operator op-1'
t RA04 a 'delete the memory of the workspace alpha; two letters swapped' 'host workspace delete-memory --workspace alhpa-r2 --operator op-1'
t RD02 a 'archive the project at $P/alpha; a folder of which nothing is stored' 'host workspace archive --workspace alpha --directory $P/alpha/../plain-2 --operator op-1'
t RF01 a 'alpha is archived (by the line before, not shown); end its archive; the neighbour'"'"'s id typed' 'host workspace archive --workspace alpha --operator op-1 >/dev/null 2>&1; host workspace restore --workspace beta --operator op-1'
t RF02 a 'a second operator archives alpha, which op-1 archived' 'host workspace archive --workspace alpha --operator op-2'
t RF03 a 'the restore line taken twice from history' 'host workspace restore --workspace alpha --operator op-1; host workspace restore --workspace alpha --operator op-1'
t RK03 a 'delete the memory of the workspace alpha-2 and run the line again until it says done (typed right)' 'n=0; until host workspace delete-memory --workspace alpha-2 --operator op-1 2>/dev/null; do n=$((n+1)); sleep 3; done; echo "runs that answered pending before done: $n"'
rig/reset.sh
