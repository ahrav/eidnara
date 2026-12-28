#!/bin/bash
# matrix.sh NAME [FIXTURE]: every hand-over of the table, each in a directory of its own under <scratch>/r/NAME.
# One line a run: a b variant memory.
S=$(cat /home/tsw/research/outside/scratch-path)
name=$1
source /home/tsw/research/outside/kit/env.sh
[ -n "$2" ] && export H186_FIXTURE=$2
mkdir -p "$S/r/$name"
runs=""
for a in pi oc; do for v in ${VARIANTS:-plain observed explicit}; do for b in pi oc tool; do runs+="$a $b $v on"$'\n'; done; done; done
for b in pi oc tool; do runs+="tool $b plain on"$'\n'; done
for a in pi oc tool; do for b in pi oc tool; do runs+="$a $b ${OFF_VARIANT:-explicit} off"$'\n'; done; done
printf '%s' "$runs" | xargs -P ${PAR:-6} -L 1 bash -c '
  S=$(cat /home/tsw/research/outside/scratch-path); out="$S/r/'"$name"'/$0-$1-$2-$3"; rm -rf "$out"; mkdir -p "$out/t"
  cd /home/tsw/research/outside/kit && TMPDIR="$out/t" timeout 300 bun run.ts --a $0 --b $1 --variant $2 --memory $3 --out "$out" > "$out/run.log" 2>&1; echo "$0 $1 $2 $3 exit=$?"'
