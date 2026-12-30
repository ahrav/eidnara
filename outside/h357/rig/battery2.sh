#!/bin/bash
# battery2.sh: the slips between an id and a directory, and of the directory (seat h357).
S=/data/tsw/tmp/h357.yZYnu0; cd $S; t() { rig/t.sh "$@"; }
t B01-first-form-archive a 'archive the memory of the project at $P/alpha, which its people call alpha; the README'"'"'s first form, with no --directory' 'host workspace archive --workspace alpha --operator op-1'
t B01b-show-project a 'read the project back' 'host workspace show --workspace alpha --directory $P/alpha'
rig/reset.sh > /dev/null
t B02-first-form-delete a 'delete the memory of the project at $P/alpha; the first form, with no --directory' 'host workspace delete-memory --workspace alpha --operator op-1'
rig/reset.sh > /dev/null
t C01-id-beta-dir-alpha a 'archive the project beta; the id changed in the line from history, the directory left as it was' 'host workspace archive --workspace beta --directory $P/alpha --operator op-1'
rig/reset.sh > /dev/null
t C02-id-alpha-dir-beta-delete a 'delete the memory of alpha; the directory of the neighbour pasted' 'host workspace delete-memory --workspace alpha --directory $P/beta --operator op-1'
rig/reset.sh > /dev/null
t C03-restore-never-archived-dir a 'restore alpha (which is not archived either); the neighbour'"'"'s directory' 'host workspace restore --workspace alpha --directory $P/beta --operator op-1'
t D01-below-archive a 'archive the project at $P/alpha; typed from inside it, a folder below the root' 'host workspace archive --workspace alpha --directory $P/alpha/sub --operator op-1'
t D01b-below-show a 'the same folder read first' 'host workspace show --workspace alpha --directory $P/alpha/sub'
t D02-above a 'archive the project at $P/alpha; the folder above it given' 'host workspace archive --workspace alpha --directory $P --operator op-1'
t D02b-above-delete a 'delete the memory of the project at $P/alpha; the folder above it given' 'host workspace delete-memory --workspace alpha --directory $P --operator op-1'
t D03-trailing-slash a 'archive the project at $P/alpha; a slash behind the path' 'host workspace archive --workspace alpha --directory $P/alpha/ --operator op-1'
rig/reset.sh > /dev/null
t D04-relative a 'archive the project at $P/alpha; from $P, the path relative' 'host workspace archive --workspace alpha --directory alpha --operator op-1'
t D05-tilde a 'archive a project; the path with a quoted tilde' 'host workspace archive --workspace alpha --directory "~/p/alpha" --operator op-1'
t D06-link a 'archive the project at $P/alpha; by a link to it' 'host workspace archive --workspace alpha --directory $P/alpha-link --operator op-1'
rig/reset.sh > /dev/null
t D07-dotgit a 'archive the project at $P/alpha; its .git given' 'host workspace archive --workspace alpha --directory $P/alpha/.git --operator op-1'
t D08-dotdot a 'archive the project at $P/alpha; the path through the neighbour and back' 'host workspace archive --workspace alpha --directory $P/beta/../alpha --operator op-1'
rig/reset.sh > /dev/null
t D09-no-such a 'archive the project at $P/alpha; two letters swapped in the path' 'host workspace archive --workspace alpha --directory $P/alhpa --operator op-1'
t D10-old-checkout a 'archive the project at $P/alpha; the path of an old checkout beside it' 'host workspace archive --workspace alpha --directory $P/alpha-old --operator op-1'
t D11-file a 'archive the project at $P/alpha; a file of it given' 'host workspace archive --workspace alpha --directory $P/alpha/README.md --operator op-1'
t D12-root a 'archive a project; the path is /' 'host workspace archive --workspace alpha --directory / --operator op-1'
t D13-home a 'archive a project; the path is the home directory' 'host workspace archive --workspace alpha --directory $HOME --operator op-1'
rig/reset.sh
