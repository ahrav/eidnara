#!/bin/bash
# One lane of seat h327's walk between two other builds: OLD=N NEW=T lane2.sh <lane> <port> "<order> <PO|OP> <repo|plain>" ...
# The cell's name ends in -$OLD$NEW. The base home h-$OLD holds what the README's steps wrote for i-$OLD.
S=/data/tsw/tmp/h327.plUT
lane=$1; port=$2; shift 2
cd $S/rig || exit 9
for spec in "$@"; do
  set -- $spec
  tag="-$OLD$NEW$RUN"
  cell="$1-$2-$3$tag"
  echo "$(date -u +%T) lane $lane starts: $spec $tag"
  rm -rf "$S/d/$cell" "$S/w/$cell" "$S/hl-$cell"
  case "$1" in
    Bi|C1|C2|Ec|Zi|Zr)
      rm -rf $S/tar-$cell $S/iu-$cell; mkdir -p $S/tar-$cell && cp $S/tar-$OLD/*.tgz $S/tar-$cell/
      cp -a $S/i-$OLD $S/iu-$cell
      sed "s|tar-$OLD|tar-$cell|g" $S/i-$OLD/package.json > $S/iu-$cell/package.json
      $S/rig/setup-home.sh $S/hl-$cell iu-$cell > $S/out/$cell.setup-home.log 2>&1
      cp -a $S/h/.config/opencode/node_modules $S/h/.config/opencode/package.json $S/h/.config/opencode/package-lock.json $S/hl-$cell/.config/opencode/
      ;;
    *) $S/rig/mkhome.sh "$cell" h-$OLD > /dev/null ;;
  esac
  timeout 1500 /usr/bin/bun walk.ts "$lane" "$port" $spec "$tag" > $S/out/$cell.log 2>&1
  echo "$(date -u +%T) lane $lane ended: $spec $tag (exit $?)"
  mkdir -p $S/out/$cell-logs
  cp $S/d/$cell/.eidnara-coordination/eidnara.log $S/out/$cell-logs/daemon.log 2>/dev/null
  rm -rf "$S/d/$cell" "$S/hl-$cell/.local" "$S/hl-$cell/.cache"
  case "$1" in Bi|C1|C2|Ec|Zi|Zr) rm -rf "$S/iu-$cell" "$S/tar-$cell";; esac
done
echo "LANE-DONE $(date -u +%T)"
