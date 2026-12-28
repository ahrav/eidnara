#!/bin/bash
# gwpair.sh: the same Finds and Reads of version 1 through release 1's pinned gateway and through the tip's, each
# on a fresh copy of the stopped release-1 root (at <S>/k/d) with its own build's daemon, and the two files compared.
S=$(cat /home/tsw/h184-scratch-path)
L=/home/tsw/research/outside/lab
E=/home/tsw/research/outside/evidence
. /home/tsw/research/outside/proxy/env.sh
for build in pin tip; do
  H184_TARGET=k "$L/restore.sh"
  "$L/host.sh" $build "$S/k/d" start+ | cut -c1-90
  sleep 3
  case $build in pin) bin=$S/pin/build/payload/bin/eidnara-host;; tip) bin=$S/tipbuild/payload/bin/eidnara-host;; esac
  (cd "$L/tools" && H184_S=$S bun gwread.ts "$bin" "$S/k/d" "$E/gw.$build.txt")
  "$L/host.sh" $build "$S/k/d" stop | cut -c1-80
done
echo "lines: $(wc -l < "$E/gw.pin.txt") (release 1) $(wc -l < "$E/gw.tip.txt") (tip); lines that differ: $(diff "$E/gw.pin.txt" "$E/gw.tip.txt" | grep -c '^[<>]')"
