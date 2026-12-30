#!/bin/sh
# Seat h345: witness.sh with one more field: a mark that is written on the first place (an extended attribute of its
# root, as a product could write one at its first bind) and read again behind the act (research file).
# For each way and each control: the fields of the project root before and after, and which of them changed.
# usage: witness.sh <empty work dir>
set -eu
W=$1
G="git -c user.name=h345 -c user.email=h345@example.invalid -c init.defaultBranch=main"
export GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=/dev/null

repo() { mkdir -p "$1"; echo "$2" > "$1/README.md"; (cd "$1" && $G init -q && $G add -A && $G commit -q -m "$2"); }
plain() { mkdir -p "$1"; echo "$2" > "$1/README.md"; }

# One line of fields for the directory that a path resolves to.
fields() {
    r=$(realpath "$1")
    gen=$(lsattr -dv "$r" 2>/dev/null | cut -d' ' -f1); [ -n "$gen" ] || gen=none
    mnt=$(findmnt -n -o ID -T "$r" | tr -d ' ')
    if [ -e "$r/.git" ]; then
        gitino=$(stat -c %i "$r/.git"); gitborn=$(stat -c %w "$r/.git" | cut -d' ' -f1-2)
        root=$(cd "$r" && $G rev-list --max-parents=0 HEAD 2>/dev/null | sort | head -1 | cut -c1-12)
    else gitino=none; gitborn=none; root=none; fi
    mark=$(getfattr -n user.h345.place --only-values "$r" 2>/dev/null || true); [ -n "$mark" ] || mark=none
    echo "mark=$mark realpath=$r dev=$(stat -c %d "$r") mount=$mnt ino=$(stat -c %i "$r") born=$(stat -c %w "$r" | cut -d' ' -f1-2 | tr ' ' T) gen=$gen git_ino=$gitino git_born=$(echo "$gitborn" | tr ' ' T) root_commit=$root"
}

# Prints the names of the fields that differ between two lines of fields().
changed() {
    out=""
    for k in mark realpath dev mount ino born gen git_ino git_born root_commit; do
        a=$(echo "$1" | tr ' ' '\n' | grep "^$k=" | cut -d= -f2-)
        b=$(echo "$2" | tr ' ' '\n' | grep "^$k=" | cut -d= -f2-)
        [ "$a" = "$b" ] || out="$out $k"
    done
    [ -n "$out" ] && echo "$out" || echo " (nothing)"
}

run() { # id, title, path, act
    id=$1; title=$2; p=$3; act=$4
    setfattr -n user.h345.place -v "first-of-$id" "$(realpath "$p")"
    before=$(fields "$p")
    sleep 0.01
    eval "$act"
    after=$(fields "$p")
    echo "== $id | $title"
    echo "   before: $before" | sed "s|$W|\$W|g"
    echo "   after:  $after" | sed "s|$W|\$W|g"
    echo "   changed:$(changed "$before" "$after")"
}

b=$W/A; plain $b/proj first
run A "a plain folder deleted and made again" $b/proj "rm -rf $b/proj; plain $b/proj second"
b=$W/B; repo $b/proj first
run B "a checkout deleted and another repository made at its path" $b/proj "rm -rf $b/proj; repo $b/proj second"
b=$W/C; repo $b/proj first; repo $b/other second
run C "a checkout moved away and another checkout moved to its path" $b/proj "mv $b/proj $b/first-moved; mv $b/other $b/proj"
b=$W/D; plain $b/proj first; plain $b/other second
run D "a plain folder moved away and another folder moved to its path" $b/proj "mv $b/proj $b/first-moved; mv $b/other $b/proj"
b=$W/E; repo $b/vol/proj first; repo $b/vol2/proj second
run E "the directory above the project replaced as a whole" $b/vol/proj "mv $b/vol $b/vol1; mv $b/vol2 $b/vol"
b=$W/F; repo $b/main first; (cd $b/main && $G worktree add -q $b/wt -b one)
run F "a linked worktree removed and another added at its path" $b/wt "(cd $b/main && $G worktree remove $b/wt && $G worktree add -q $b/wt -b two)"
b=$W/G; plain $b/t1 first; plain $b/t2 second; ln -s t1 $b/cur
run G "a link at the project's path turned to another directory" $b/cur "ln -sfn t2 $b/cur"
b=$W/H; plain $b/v1/proj first; plain $b/v2/proj second; ln -s v1 $b/vol
run H "a link above the project turned" $b/vol/proj "ln -sfn v2 $b/vol"
b=$W/I; plain $b/rel first; ln -s rel $b/cur
run I "a link's target deleted and made again" $b/cur "rm -rf $b/rel; plain $b/rel second"
b=$W/J; plain $b/proj first; plain $b/elsewhere second
run J "a directory moved away and a link to another directory left at its path" $b/proj "mv $b/proj $b/first-moved; ln -s elsewhere $b/proj"
b=$W/B2; repo $b/src first; $G clone -q $b/src $b/proj
run B2 "a clone deleted and the same repository cloned again at its path" $b/proj "rm -rf $b/proj; $G clone -q $b/src $b/proj"

echo "-- controls: the same place, where no check should speak"
b=$W/K1; repo $b/proj first
run K1 "control: nothing done" $b/proj "true"
run K2 "control: a commit made in the checkout" $b/proj "(cd $b/proj && echo more >> README.md && $G commit -q -am more)"
run K3 "control: git gc --aggressive --prune=now" $b/proj "(cd $b/proj && $G gc -q --aggressive --prune=now)"
run K4 "control: files and folders added and removed inside" $b/proj "mkdir $b/proj/src; echo a > $b/proj/src/a; rm $b/proj/README.md"
run K5 "control: chmod, touch and a rename of a file at the root" $b/proj "chmod 750 $b/proj; touch $b/proj; mv $b/proj/src $b/proj/lib"
run K6 "control: moved away and moved back" $b/proj "mv $b/proj $b/aside; mv $b/aside $b/proj"
run K7 "control: a branch switched and a stash made" $b/proj "(cd $b/proj && $G checkout -q -b other && echo z > z && $G stash -q -u)"
echo "-- restores: the same project in the person's eyes, on new inodes"
b=$W/R1; plain $b/proj first
run R1 "restore: a plain folder put back with cp -a from a copy" $b/proj "cp -a $b/proj $b/copy; rm -rf $b/proj; cp -a $b/copy $b/proj"
b=$W/R2; repo $b/proj first
run R2 "restore: a checkout put back with cp -a from a copy" $b/proj "cp -a $b/proj $b/copy; rm -rf $b/proj; cp -a $b/copy $b/proj"
b=$W/R3; repo $b/proj first
run R3 "restore: a checkout put back from a tar archive" $b/proj "tar -C $b -cf $b/p.tar proj; rm -rf $b/proj; tar -C $b -xf $b/p.tar"
b=$W/R4; plain $b/proj first
run R4 "restore: a plain folder put back from a tar archive made and read with --xattrs" $b/proj "tar --xattrs -C $b -cf $b/p.tar proj; rm -rf $b/proj; tar --xattrs -C $b -xf $b/p.tar"
b=$W/R5; plain $b/proj first
run R5 "restore: a plain folder put back with rsync -a (no -X)" $b/proj "rsync -a $b/proj/ $b/copy/; rm -rf $b/proj; rsync -a $b/copy/ $b/proj/"
b=$W/R6; plain $b/proj first
run R6 "restore: a plain folder put back with rsync -aX" $b/proj "rsync -aX $b/proj/ $b/copy/; rm -rf $b/proj; rsync -aX $b/copy/ $b/proj/"
