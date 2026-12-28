#!/bin/bash
# matrix2.sh NAME: the second round of the table (natural wording), each run in a directory of its own under <scratch>/r/NAME.
S=$(cat /home/tsw/research/outside/scratch-path)
name=$1
source /home/tsw/research/outside/kit/env.sh
mkdir -p "$S/r/$name"
runs=""
for a in pi oc; do for v in ${VARIANTS:-plain observed guessed explicit}; do for b in pi oc tool; do runs+="$a $b $v on"$'\n'; done; done; done
for v in ${TOOL_VARIANTS:-plain seeded}; do for b in pi oc tool; do runs+="tool $b $v on"$'\n'; done; done
[ "${OFF:-1}" = 1 ] && for a in pi oc tool; do for b in pi oc tool; do runs+="$a $b ${OFF_VARIANT:-explicit} off"$'\n'; done; done
printf '%s' "$runs" | xargs -P ${PAR:-10} -L 1 bash -c '
  S=$(cat /home/tsw/research/outside/scratch-path); out="$S/r/'"$name"'/$0-$1-$2-$3"; rm -rf "$out"; mkdir -p "$out/t"
  cd /home/tsw/research/outside/kit && TMPDIR="$out/t" timeout 420 bun run.ts --a $0 --b $1 --variant $2 --memory $3 --out "$out" > "$out/run.log" 2>&1; echo "$0 $1 $2 $3 exit=$?"'
