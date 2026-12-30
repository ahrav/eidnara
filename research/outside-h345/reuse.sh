#!/bin/sh
# Seat h345: how often a directory deleted and made again at one path gets the inode number it had (research file).
# usage: reuse.sh <dir> <trials> <mode>   mode: bare (rmdir; mkdir) or tree (rm -rf of a small tree; mkdir with files)
dir=$1; n=$2; mode=$3
cd "$dir" || exit 2
same_ino=0; same_both=0; same_gen=0; i=0
rm -rf p; mkdir p
while [ $i -lt $n ]; do
    if [ "$mode" = tree ]; then mkdir -p p/src p/.git; echo x > p/README; echo y > p/src/a; fi
    before=$(stat -c '%i %w' p); ino1=${before%% *}
    gen1=$(lsattr -dv p 2>/dev/null | cut -d' ' -f1)
    rm -rf p; mkdir p
    after=$(stat -c '%i %w' p); ino2=${after%% *}
    gen2=$(lsattr -dv p 2>/dev/null | cut -d' ' -f1)
    [ "$ino1" = "$ino2" ] && same_ino=$((same_ino+1))
    [ "$before" = "$after" ] && same_both=$((same_both+1))
    [ "$ino1" = "$ino2" ] && [ -n "$gen1" ] && [ "$gen1" = "$gen2" ] && same_gen=$((same_gen+1))
    i=$((i+1))
done
rm -rf p
echo "fs=$(stat -f -c %T .) mode=$mode trials=$n same_inode=$same_ino same_inode_and_birth=$same_both same_inode_and_generation=$same_gen"
