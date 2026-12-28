#!/bin/bash
# stop-root.sh ROOT: ends seat h203's driver of ROOT, the harness processes it started there, and the daemon of ROOT.
ROOT=$1
[ -f "$ROOT.pid" ] && kill "$(cat "$ROOT.pid")" 2>/dev/null
sleep 1
for p in /proc/[0-9]*; do
  pid=${p#/proc/}
  [ "$pid" = "$$" ] && continue
  if tr '\0' '\n' < "$p/environ" 2>/dev/null | grep -q "^XDG_DATA_HOME=$ROOT/d$"; then
    comm=$(cat "$p/comm" 2>/dev/null)
    echo "ending $pid ($comm)"
    kill "$pid" 2>/dev/null
  fi
done
sleep 2
env -i bash -c '. /home/tsw/research/outside/rig/env.sh && XDG_DATA_HOME="$0/d" XDG_CONFIG_HOME="$0/oc/config" node /data/tsw/tmp/h203.7HmyZL/inst/node_modules/@eidnara/cli/dist/index.js daemon stop' "$ROOT" 2>&1 | head -2
for p in /proc/[0-9]*; do
  exe=$(readlink "$p/exe" 2>/dev/null)
  case "$exe" in "$ROOT"/*) echo "still running: ${p#/proc/} $exe";; esac
done
