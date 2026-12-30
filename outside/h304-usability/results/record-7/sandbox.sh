#!/bin/sh
export AB_PATH="$PATH" AB_HOME="$HOME"
export PATH=/data/tsw/tmp/h304.Ley7/stand-ins:/usr/bin:/bin
exec sudo -n --preserve-env unshare --mount --pid --fork --mount-proc --propagation private /bin/sh -c '
set -e
export PATH=/data/tsw/tmp/h304.Ley7/stand-ins:/usr/bin:/bin
own="$1"
shift
keep=""
while [ "$1" != "--" ]; do keep="$keep $1"; shift; done
shift
st=$(mktemp -d /dev/shm/abst.XXXXXX)
n=0
for p in "$own" $keep; do n=$((n + 1)); mkdir "$st/$n"; mount --rbind "$p" "$st/$n"; done
mount -t tmpfs -o mode=1777 tmpfs /tmp
mount -t tmpfs -o mode=1777 tmpfs /data/tsw/tmp/h304.Ley7/h
n=1
real=""
for p in $keep; do n=$((n + 1)); mkdir -p "$p"; p=$(readlink -f "$p"); mount --rbind "$st/$n" "$p"; real="$real $p"; done
while read -r _ _ _ _ at _; do
for p in $real; do case "$at/" in "$p"/*) mount -o remount,bind,ro "$at"; break;; esac; done
done < /proc/self/mountinfo
mkdir -p "$own"
mount --rbind "$st/1" "$own"
cd "$PWD"
for p in "$st"/*; do umount -R "$p" || true; done
rmdir "$st"/* "$st" || true
home="HOME=$AB_HOME"
[ -n "$AB_HOME" ] || home=-uHOME
setpriv --reuid=1001 --regid=1001 --init-groups --no-new-privs --inh-caps=-all --bounding-set=-all -- env --default-signal=INT,TERM -u AB_PATH -u AB_HOME -u SUDO_COMMAND -u SUDO_USER -u SUDO_UID -u SUDO_GID "$home" PATH="$AB_PATH" "$@"
exit 0' sh "$@"
