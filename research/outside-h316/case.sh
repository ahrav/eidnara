#!/usr/bin/env bash
# One case: the home as it stood behind the acts, a copy returned one way, and a look. usage: case.sh NAME
set -uo pipefail
export PATH=/opt/node/line-24/bin:$PATH
S=$(cat ~/research/outside/scratch-path); H=$S/h; SN=$S/snap
name=$1; out=${2:-$1}
FILTER=(--max-size=100M --exclude=node_modules --exclude=.cache --exclude=cache --exclude='*.sock')
base() { rm -rf "$H"; cp -a "$SN/$1" "$H"; }
tipinst() { rm -rf "$H/inst/node_modules" "$H/inst/package-lock.json"; cp -a "$S/insttip/node_modules" "$S/insttip/package.json" "$S/insttip/package-lock.json" "$H/inst/"; }
case $name in
  after-control) base after ;;
  c1-whole) base c1-night ;;
  c1-dataroot) base after; rm -rf "$H/data/eidnara"; cp -a "$SN/c1-night/data/eidnara" "$H/data/" ;;
  c1-datahome) base after; rm -rf "$H/data"; cp -a "$SN/c1-night/data" "$H/" ;;
  c1-settings) base after; rm -rf "$H/config"; cp -a "$SN/c1-night/config" "$H/" ;;
  c1-context) base after; rm -rf "$H/data/eidnara/context"; cp -a "$SN/c1-night/data/eidnara/context" "$H/data/eidnara/" ;;
  c1-kernel) base after; rm -rf "$H/data/eidnara/context/kernel"; cp -a "$SN/c1-night/data/eidnara/context/kernel" "$H/data/eidnara/context/" ;;
  c1-storedb) base after; rm -f "$H"/data/eidnara/context/store.db*; cp -a "$SN"/c1-night/data/eidnara/context/store.db* "$H/data/eidnara/context/" ;;
  c1-pisessions) base after; rm -rf "$H/.pi/agent/sessions"; cp -a "$SN/c1-night/.pi/agent/sessions" "$H/.pi/agent/" ;;
  c2-whole) base c2-open ;;
  c2-dataroot) base after; rm -rf "$H/data/eidnara"; cp -a "$SN/c2-open/data/eidnara" "$H/data/" ;;
  c3-whole) rm -rf "$H"; mkdir "$H"; rsync -a "${FILTER[@]}" "$SN/c1-night/" "$H/"
            mkdir -p "$H/inst"; cp -a "$S/inst29/node_modules" "$S/inst29/package.json" "$S/inst29/package-lock.json" "$H/inst/" ;;
  c3-dataroot) base after; rm -rf "$H/data/eidnara"; rsync -a "${FILTER[@]}" "$SN/c1-night/data/eidnara" "$H/data/" ;;
  c3-same) base after; mv "$H/data/eidnara" "$H/data/eidnara.full"; rsync -a "${FILTER[@]}" "$H/data/eidnara.full/" "$H/data/eidnara/"; rm -rf "$H/data/eidnara.full" ;;
  c1-kernelfile) base after; rm -f "$H"/data/eidnara/context/kernel/kernel.sqlite*; cp -a "$SN/c1-night/data/eidnara/context/kernel/kernel.sqlite" "$H/data/eidnara/context/kernel/" ;;
  c1-kernelfile-accept) base after; rm -f "$H"/data/eidnara/context/kernel/kernel.sqlite*; cp -a "$SN/c1-night/data/eidnara/context/kernel/kernel.sqlite" "$H/data/eidnara/context/kernel/"; rm -f "$H/data/eidnara/context/kernel/acknowledged-commits" ;;
  c3-whole-nokernel) rm -rf "$H"; mkdir "$H"; rsync -a "${FILTER[@]}" --exclude=kernel.sqlite "$SN/c1-night/" "$H/"
            mkdir -p "$H/inst"; cp -a "$S/inst29/node_modules" "$S/inst29/package.json" "$S/inst29/package-lock.json" "$H/inst/" ;;
  c3-whole-nostore) rm -rf "$H"; mkdir "$H"; rsync -a "${FILTER[@]}" --exclude='store.db*' "$SN/c1-night/" "$H/"
            mkdir -p "$H/inst"; cp -a "$S/inst29/node_modules" "$S/inst29/package.json" "$S/inst29/package-lock.json" "$H/inst/" ;;
  tip-control) base after; tipinst ;;
  tip-dataroot) base after; tipinst; rm -rf "$H/data/eidnara"; cp -a "$SN/c1-night/data/eidnara" "$H/data/" ;;
  tip-context) base after; tipinst; rm -rf "$H/data/eidnara/context"; cp -a "$SN/c1-night/data/eidnara/context" "$H/data/eidnara/" ;;
  tip-kernelfile) base after; tipinst; rm -f "$H"/data/eidnara/context/kernel/kernel.sqlite*; cp -a "$SN/c1-night/data/eidnara/context/kernel/kernel.sqlite" "$H/data/eidnara/context/kernel/" ;;
  sync-whole) base after; rsync -a --update "$SN/c1-night/" "$H/" ;;
  sync-whole2) base after; find "$H/inst" -exec touch -h {} +; rsync -a --update "$SN/c1-night/" "$H/" ;;
  sync-dataroot) base after; rsync -a --update "$SN/c1-night/data/eidnara/" "$H/data/eidnara/" ;;
  merge-m2context) base after; rm -rf "$H/data/eidnara/context"; cp -a "$SN/m2-after/data/eidnara/context" "$H/data/eidnara/" ;;
  m2-serves) base m2-after ;;
  *) echo "no case $name"; exit 2 ;;
esac
cd ~/research/outside && bun look.ts "$out" > "$S/look-$out.log" 2>&1
echo "$out: $(grep -c . "$S/look-$out.log") lines, $(date -u +%T)"
