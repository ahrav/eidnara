#!/bin/bash
# battery6.sh: a link that points at the neighbour, the wait behind a delete, and a loop until done (seat h357).
S=/data/tsw/tmp/h357.yZYnu0; cd $S; t() { rig/t.sh "$@"; }
t K01-link-to-neighbour-show a 'read the project alpha by the link alpha-current, which points at the neighbour'"'"'s folder' 'host workspace show --workspace alpha --directory $P/alpha-current'
t K02-link-to-neighbour-delete a 'delete the memory of the project alpha by the link alpha-current, which points at the neighbour'"'"'s folder' 'host workspace delete-memory --workspace alpha --directory $P/alpha-current --operator op-1'
rig/reset.sh > /dev/null
t K03-delete-until-done-right a 'delete the memory of the workspace alpha-2 and run the line again until it says done, as the README says (typed right)' 'n=0; until host workspace delete-memory --workspace alpha-2 --operator op-1 2>/dev/null; do n=$((n+1)); sleep 3; done; echo "runs that answered pending before done: $n"'
t K04-delete-until-done-typo a 'the same loop; two letters swapped in the id' 'n=0; until host workspace delete-memory --workspace alhpa-2 --operator op-1 2>/dev/null; do n=$((n+1)); sleep 3; done; echo "runs that answered pending before done: $n"'
t K05-and-then a 'a script that goes on only behind a delete that succeeded: right id, then mistyped id' 'host workspace delete-memory --workspace Alpha --operator op-1 >/dev/null 2>&1 && echo "right id: the script goes on" || echo "right id: the script stops (exit $?)"; host workspace delete-memory --workspace Alhpa --operator op-1 >/dev/null 2>&1 && echo "mistyped id: the script goes on" || echo "mistyped id: the script stops (exit $?)"'
rig/reset.sh > /dev/null
t K06-restore-other-root b 'end the archive of the project at $P/beta of root a (it is open); the shell of root b, which holds nothing of that folder' 'host workspace restore --workspace beta --directory $P/beta --operator op-1'
rig/census.sh
