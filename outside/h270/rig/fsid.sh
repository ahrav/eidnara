#!/bin/bash
# Seat h270: what four identities of a plain folder say behind what people do to folders, on this host's file systems.
# The identities: the real path (what the tip keys a project by), the device and inode behind the name, the same with
# the birth time beside it, an extended attribute on the directory, and a marker file inside it.
# Usage: bash fsid.sh <scratch dir on the data volume> <scratch dir on another file system>
set -u
W=$1; X=$2
rm -rf "$W" "$X"; mkdir -p "$W" "$X"
cd "$W" || exit 9
id() { # prints: realpath | dev:ino | birth | xattr | marker
  local d=$1
  printf '%s | %s | %s | %s | %s\n' "$(realpath "$d")" "$(stat -L -c '%d:%i' "$d")" "$(stat -L -c '%W' "$d")" \
    "$(getfattr --only-values -n user.h270.project "$d" 2>/dev/null || echo none)" "$(cat "$d/.h270-id" 2>/dev/null || echo none)"
}
fresh() { rm -rf "$W/plain"; mkdir "$W/plain"; echo one > "$W/plain/notes.txt"; setfattr -n user.h270.project -v P1 "$W/plain"; echo P1 > "$W/plain/.h270-id"; }
row() { printf '%-34s %s\n' "$1" "$2"; }

fresh; row "the folder as made" "$(id plain)"
mv plain plain-renamed; row "rename (mv, same parent)" "$(id plain-renamed)"; mv plain-renamed plain
mkdir -p far/away; mv plain far/away/plain; row "move (mv, same file system)" "$(id far/away/plain)"; mv far/away/plain plain
mv plain "$X/plain"; row "move (mv, to another file system)" "$(id "$X/plain")"
mv "$X/plain" plain; row "moved back from there" "$(id plain)"
fresh; row "(made anew for the copies)" "$(id plain)"
cp -r plain copy-r; row "copy (cp -r)" "$(id copy-r)"
cp -a plain copy-a; row "copy (cp -a)" "$(id copy-a)"
rsync -a plain/ copy-rsync/; row "copy (rsync -a)" "$(id copy-rsync)"
rsync -aX plain/ copy-rsyncX/; row "copy (rsync -aX)" "$(id copy-rsyncX)"
mkdir untar && tar -C plain -cf - . | tar -C untar -xf -; row "copy (tar | tar)" "$(id untar)"
ln -s plain link; row "second path (a symbolic link)" "$(id link)"
row "second path (plain/../plain/)" "$(id plain/../plain/)"
(cd plain && git init -q -b main . ); row "git init" "$(id plain)"
(cd plain && git add -A && git -c user.name=h270 -c user.email=h270@example.invalid commit -qm first); row "first commit" "$(id plain)"
row "the parent" "$(id .)"
before=$(stat -c '%i %W %w' plain); rm -rf plain; mkdir plain; after=$(stat -c '%i %W %w' plain)
row "deleted, a new folder at the path" "$(id plain)"
echo "   inode and birth before: $before"
echo "   inode and birth after:  $after"
# How often a new directory takes the inode of one just removed, and whether the birth time tells the two apart.
reused=0; same_birth=0
for n in $(seq 1 200); do
  mkdir "r$n"; a=$(stat -c '%i' "r$n"); ab=$(stat -c '%w' "r$n"); rmdir "r$n"; mkdir "s$n"; b=$(stat -c '%i' "s$n"); bb=$(stat -c '%w' "s$n"); rmdir "s$n"
  if [ "$a" = "$b" ]; then reused=$((reused+1)); [ "$ab" = "$bb" ] && same_birth=$((same_birth+1)); fi
done
echo "inode taken again by the next new directory: $reused of 200; of those with an equal birth time: $same_birth"
