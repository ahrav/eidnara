#!/bin/bash
# usage: daemon.sh <root> <start|stop|status|restart>
W=$(cat /data/tsw/tmp/h677.room)
P="$W/inst/node_modules/@eidnara/host-linux-x64-gnu"
digest=$(head -c -1 "$P/payload-manifest.json" | sha256sum | cut -d ' ' -f 1)
root="$1"; act="$2"
mkdir -m 700 -p "$root"
case "$act" in
  start|restart) HOME="$W/home" XDG_DATA_HOME="$root" "$P/payload/bin/eidnara-host" "$act" --payload-dir "$P" --payload-manifest-digest "$digest" < /dev/null ;;
  *) HOME="$W/home" XDG_DATA_HOME="$root" "$P/payload/bin/eidnara-host" "$act" ;;
esac
