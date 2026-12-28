#!/bin/bash
# snapdiff.sh NAME [AGAINST]: copies the data root as it stands to <S>/snap/NAME and prints what differs from the
# snapshot AGAINST (default: base): files by path, size and hash, and each table of the two stores by rows.
S=$(cat /home/tsw/h184-scratch-path)
L=/home/tsw/research/outside/lab
name=$1; against=${2:-base}
mkdir -p "$S/snap"
[ -d "$S/snap/$name" ] || cp -a "$S/r1/d" "$S/snap/$name" 2>/dev/null
[ -d "$S/snap/$against" ] || cp -a "$S/base/d" "$S/snap/$against"
"$L/filelist.sh" "$S/snap/$against/eidnara" > "$S/snap/$against.files" 2>/dev/null
"$L/filelist.sh" "$S/snap/$name/eidnara" > "$S/snap/$name.files" 2>/dev/null
echo "## files under eidnara/: $against -> $name (< gone or changed, > new or changed)"
diff "$S/snap/$against.files" "$S/snap/$name.files" | grep -E '^[<>]' | grep -v -E 'model_execution/runs/|direct-host.log' | head -${3:-80}
for db in context/store.db context/kernel/kernel.sqlite; do
  echo "## $db: table rows($against) rows($name) only-in-$against only-in-$name (tables with a difference)"
  "$L/dbdiff.sh" "$S/snap/$against/eidnara/$db" "$S/snap/$name/eidnara/$db" | awk '$2!=$3 || $4!=0 || $5!=0'
done
