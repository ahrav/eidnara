#!/bin/bash
# battery4.sh: the shell with no data root named, the erase of one memory, and the seeding put that creates (seat h357).
# The keys: ka and ka2 are memories of the workspace alpha, kb one of the workspace beta, kp and kp2 of the project at $P/alpha, all of root a.
S=/data/tsw/tmp/h357.yZYnu0; cd $S; t() { rig/t.sh "$@"; }
t G09-no-root-show none 'the count of the workspace alpha of root a; a new shell in which XDG_DATA_HOME is not set, on a machine whose home holds a running product' 'host workspace show --workspace alpha'
t G10-no-root-archive none 'archive the workspace alpha of root a; XDG_DATA_HOME not set' 'host workspace archive --workspace alpha --operator op-1'
t G11-no-root-delete-project none 'delete the memory of the project at $P/alpha in root a; XDG_DATA_HOME not set' 'host workspace delete-memory --workspace alpha --directory $P/alpha --operator op-1'
rig/reset.sh > /dev/null
t I01-erase-right a 'erase one memory of the workspace alpha (control, typed right)' 'host workspace erase-record --workspace alpha --key mem_fcfe6d60fc39a91827cc9112438a814a --operator op-1'
t I02-erase-neighbour-id a 'erase a memory of alpha; the neighbour'"'"'s id typed' 'host workspace erase-record --workspace beta --key mem_9dc5f1ab724b89707ee79000dba6982a --operator op-1'
t I03-erase-neighbour-key a 'erase a memory of alpha; the key of a memory of beta pasted' 'host workspace erase-record --workspace alpha --key mem_2dca8155f3feacf852cf2d1f7e44846c --operator op-1'
t I04-erase-project-key-no-dir a 'erase a memory of the project at $P/alpha; --directory left out' 'host workspace erase-record --workspace alpha --key mem_6cedb78b9a68be1ea1787579d3fb5ff7 --operator op-1'
t I05-erase-wrong-dir a 'erase a memory of the project at $P/alpha; the neighbour'"'"'s directory' 'host workspace erase-record --workspace alpha --directory $P/beta --key mem_6cedb78b9a68be1ea1787579d3fb5ff7 --operator op-1'
t I06-erase-other-root b 'erase a memory of alpha of root a; the shell of root b' 'host workspace erase-record --workspace alpha --key mem_9dc5f1ab724b89707ee79000dba6982a --operator op-1'
t I07-erase-key-typo a 'erase a memory of alpha; the last character of the key changed' 'host workspace erase-record --workspace alpha --key mem_9dc5f1ab724b89707ee79000dba69820 --operator op-1'
t I08-erase-again a 'the control'"'"'s line again from history' 'host workspace erase-record --workspace alpha --key mem_fcfe6d60fc39a91827cc9112438a814a --operator op-1'
t I09-erase-below-root a 'erase a memory of the project at $P/alpha; typed with a folder below its root' 'host workspace erase-record --workspace alpha --directory $P/alpha/sub --key mem_6cedb78b9a68be1ea1787579d3fb5ff7 --operator op-1'
t I10-erase-id-not-read a 'erase a memory of the project at $P/alpha; the id of the neighbour beside the right directory' 'host workspace erase-record --workspace beta --directory $P/alpha --key mem_472ec7cdcebd4ba5fd481c4bdc5428a0 --operator op-1'
rig/reset.sh
