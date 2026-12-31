#!/bin/bash
# Outside seat h459: one case of the example `live_question` against the seat's own service.
#
# usage: run-case.sh <case> <state.json | none> <port> <data root> <gateway program> -- <person> <workspace> <query> [<gateway argument>...]
#
# Writes ~/research/outside/cases/<case>.txt: the state, the command, the line on standard output, the lines on
# standard error, the status, the time the run took, and the service's own log of what it was asked.
S=/data/tsw/tmp/h459.IC7pb3
OUT=${OUT:-~/research/outside/cases}
mkdir -p "$OUT"
case=$1; state=$2; port=$3; root=$4; gateway=$5; shift 6
person=$1; workspace=$2; query=$3; shift 3
record="$OUT/$case.txt"
example="${EXAMPLE:-$S/eid/target/debug/examples/live_question}"
export PATH=/opt/node/line-24/bin:$PATH
rm -f "$S/svc-$case.log"
svc=
if [ "$state" != none ]; then
  bun ~/research/outside/svc.ts "$port" "$state" "$S/svc-$case.log" > "$S/svc-$case.out" 2>&1 &
  svc=$!
  for _ in $(seq 1 50); do [ -s "$S/svc-$case.log" ] && break; sleep 0.1; done
fi
address=${ADDRESS:-127.0.0.1:$port}
begin=$(date +%s%3N)
XDG_CONFIG_HOME="${CONFIG:-$S/cfg}" XDG_DATA_HOME="$root" "$example" "$address" "$person" "$workspace" "$query" "$gateway" "$@" > "$S/$case.out" 2> "$S/$case.err"
status=$?
end=$(date +%s%3N)
[ -n "$svc" ] && kill "$svc" 2>/dev/null && wait "$svc" 2>/dev/null
{
  echo "# case $case, at $(date -u +%H:%M:%S) UTC"
  if [ "$state" != none ]; then echo "# the service's state:"; head -c 1500 "$state"; echo; else echo "# no service listens at $address"; fi
  echo "\$ XDG_DATA_HOME=$root live_question $address $person $workspace '$query' $gateway $*"
  echo "--- standard output ($(wc -c < "$S/$case.out") bytes)"
  head -c 6000 "$S/$case.out"
  echo "--- standard error ($(wc -l < "$S/$case.err") lines)"
  head -c 6000 "$S/$case.err"
  echo "--- status $status, $((end - begin)) ms from $begin"
  echo "--- the service's log"
  if [ -f "$S/svc-$case.log" ]; then head -c 6000 "$S/svc-$case.log"; fi
} > "$record"
cat "$record"
