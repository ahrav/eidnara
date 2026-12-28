#!/bin/bash
# host.sh BUILD ROOT ARGS...: runs the eidnara-host of BUILD (pin = release 1's pinned archive, tip = a release build
# of b875ff971 in a payload directory of the same shape) on the data root ROOT, behind the seat's proxy, with a home
# and a configuration directory of the seat's own. `start+` stands for start with the build's payload and digest.
S=$(cat /home/tsw/h184-scratch-path)
build=$1; root=$2; shift 2
case $build in pin) dir=$S/pin/build;; tip) dir=$S/tipbuild;; tip2) dir=$S/tipbuild2;; d18) dir=$S/d18build;; *) echo "unknown build $build"; exit 2;; esac
. /home/tsw/research/outside/proxy/env.sh
mkdir -p "$S/home/.config"
digest=$(head -c -1 "$dir/payload-manifest.json" | sha256sum | cut -d ' ' -f 1)
if [ "$1" = "start+" ]; then shift; set -- start --payload-dir "$dir" --payload-manifest-digest "$digest" "$@"; fi
if [ "$1" = "restart+" ]; then shift; set -- restart --payload-dir "$dir" --payload-manifest-digest "$digest" "$@"; fi
HOME=$S/home XDG_CONFIG_HOME=$S/home/.config XDG_DATA_HOME=$root exec ${H184_WRAP:-} "$dir/payload/bin/eidnara-host" "$@" < /dev/null
