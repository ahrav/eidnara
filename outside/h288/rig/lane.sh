#!/bin/bash
# One lane of the walk: lane.sh <lane> <port> "<PO|OP> <repo|plain> <H|D|K|U> <rel|tip> [typed|stale]" ...
S=/data/tsw/tmp/h288.RugW
lane=$1; port=$2; shift 2
cd $S/rig || exit 9
for spec in "$@"; do
  set -- $spec
  cell="$1-$2-$3-$4"; [ -n "$5" ] && [ "$5" != typed ] && cell="$cell-$5"; [ -n "$6" ] && [ "$6" != typed ] && cell="$cell-d$6"; [ -n "$7" ] && cell="$cell-$7"
  echo "$(date -u +%T) lane $lane starts: $spec ($cell)"
  if [ "$3" = U ]; then
    # The person's own install directory and tarball directory, first with the release's tarballs.
    mkdir -p $S/tar-$cell $S/iu-$cell && cp $S/tar-rel/*.tgz $S/tar-$cell/
    sed "s|tar-rel|tar-$cell|g" $S/i-rel/package.json > $S/iu-$cell/package.json
    (cd $S/iu-$cell && env -i HOME=$S/h PATH=/opt/node/line-24/bin:/usr/bin:/bin npm install > install.log 2>&1; tail -1 install.log)
    $S/rig/setup-home.sh $S/hl-$cell iu-$cell | tail -3
  else
    base=h; [ "$4" = tip ] && base=h-tip
    $S/rig/mkhome.sh "$cell" $base > /dev/null
  fi
  timeout 1500 /usr/bin/bun cell.ts "$lane" "$port" $spec > $S/out/$cell.log 2>&1
  echo "$(date -u +%T) lane $lane ended: $spec (exit $?)"
  # The case has ended: its data root goes, with the copies of the harness and the model under it.
  rm -rf "$S/d/$cell" "$S/hl-$cell/.local" "$S/hl-$cell/.cache"
  [ "$3" = U ] && rm -rf "$S/iu-$cell" "$S/tar-$cell"
done
echo "LANE-DONE $(date -u +%T)"
