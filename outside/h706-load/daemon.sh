#!/bin/bash
# usage: daemon.sh <root> <start|stop|status|restart> ; seat h706: one daemon of the tip's release payload on a root of its own.
W=/data/tsw/tmp/h706.1jT5yo
P="${H706_PAYLOAD:-/data/tsw/checkout/packages/host-linux-x64-gnu}"
digest=$(head -c -1 "$P/payload-manifest.json" | sha256sum | cut -d ' ' -f 1)
root="$1"; act="$2"
mkdir -m 700 -p "$root"
case "$act" in
  start|restart) HOME="$W/home" XDG_CONFIG_HOME="$W/cfg" XDG_DATA_HOME="$root" "$P/payload/bin/eidnara-host" "$act" --payload-dir "$P" --payload-manifest-digest "$digest" < /dev/null ;;
  *) HOME="$W/home" XDG_CONFIG_HOME="$W/cfg" XDG_DATA_HOME="$root" "$P/payload/bin/eidnara-host" "$act" ;;
esac
