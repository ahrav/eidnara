#!/bin/bash
# ws.sh: the prototype's rule in one place. A workspace's memory lives in a data root of its own,
#   <base>/live/<name>     where <name> is the first 24 hex digits of the sha256 of the workspace id,
# and each act of O2.6 is an act on that root. The build is unmodified: every eidnara-host process that works for the
# workspace is started with XDG_DATA_HOME set to that root, so the workspace has a daemon and stores of its own.
#
# usage:
#   ws.sh <base> template                           a root that is started once and stopped; each later create then clones
#                                                   its eidnara/lifecycle (the payload's copy) where the file system has clones
#   ws.sh <base> create <workspace>                 a new root and its daemon; refused where the id has a root already
#   ws.sh <base> host <workspace> <args...>         eidnara-host <args...> under the workspace's root
#   ws.sh <base> archive <workspace>                stops the daemon and moves the root to <base>/archived/<name>
#   ws.sh <base> restore <workspace>                moves it back and starts the daemon
#   ws.sh <base> transfer <workspace> <other-base>  stops the daemon, copies the root without the payload's copy to
#                                                   <other-base>/live/<name>, compares the two file by file, starts the source again
#   ws.sh <base> delete <workspace>                 stops the daemon and removes the root
#   ws.sh <base> digest <workspace>                 one sha256 over every file of the root, the payload's copy left out
#   ws.sh <base> list                               each workspace of the base: state, bytes without the payload's copy
# Each act prints one JSON line. Exit 0 where the act was done, 1 where it was refused, 2 where a step failed.
S=/data/tsw/tmp/h435-fFtx8a
DIGEST=b911c35f9feb75c7746cffacf77b53d6423f0a6ff32ea00ae50e3fa4a54f758d
BIN="$S/payload/payload/bin/eidnara-host"
BASE="$1"; ACT="$2"; WS="$3"
[ -n "$BASE" ] && [ -n "$ACT" ] || { echo "usage: ws.sh <base> <act> [<workspace>] [...]" >&2; exit 1; }
mkdir -p "$BASE/live" "$BASE/archived" "$BASE/index"
name_of() { printf '%s' "$1" | sha256sum | cut -c1-24; }
NAME=$([ -n "$WS" ] && name_of "$WS")
LIVE="$BASE/live/$NAME"; ARCH="$BASE/archived/$NAME"
host() { env XDG_DATA_HOME="$1" XDG_CONFIG_HOME="$S/cfg" HOME="$S/home" "$BIN" "${@:2}"; }
start() { host "$1" start --payload-dir "$S/payload" --payload-manifest-digest "$DIGEST" < /dev/null > /dev/null 2>&1; }
stop() { host "$1" stop > /dev/null 2>&1; }
files() { (cd "$1" && find . -type f -not -path './eidnara/lifecycle/generations/*' -print0 | sort -z | xargs -0 -r sha256sum); }
bytes() { du -sb --exclude=generations "$1" | cut -f1; }
say() { printf '{"act":"%s","workspace":"%s","root":"%s",%s}\n' "$ACT" "$WS" "$NAME" "$1"; }
refuse() { say "\"done\":false,\"why\":\"$1\""; exit 1; }
fail() { say "\"done\":false,\"failed\":\"$1\""; exit 2; }

case "$ACT" in
  create)
    [ -e "$LIVE" ] && refuse "the workspace has a root"
    [ -e "$ARCH" ] && refuse "the workspace is archived"
    mkdir -m 700 "$LIVE" || fail mkdir
    printf '%s\n' "$WS" > "$BASE/index/$NAME"
    if [ -d "$BASE/template/eidnara/lifecycle" ]; then
      mkdir -m 700 "$LIVE/eidnara" && cp -a --reflink=always "$BASE/template/eidnara/lifecycle" "$LIVE/eidnara/lifecycle" || fail clone
    fi
    start "$LIVE" || fail start
    say '"done":true,"state":"live"' ;;
  template)
    [ -e "$BASE/template" ] && refuse "the base has a template"
    mkdir -m 700 "$BASE/template" || fail mkdir
    start "$BASE/template" || fail start
    stop "$BASE/template" || fail stop
    say "\"done\":true,\"bytes\":$(du -sb "$BASE/template" | cut -f1)" ;;
  host)
    [ -d "$LIVE" ] || { echo "ws.sh: the workspace has no live root" >&2; exit 1; }
    host "$LIVE" "${@:4}" ;;
  archive)
    [ -d "$LIVE" ] || refuse "the workspace has no live root"
    stop "$LIVE" || fail stop
    mv "$LIVE" "$ARCH" || fail move
    say "\"done\":true,\"state\":\"archived\",\"bytes\":$(bytes "$ARCH")" ;;
  restore)
    [ -d "$ARCH" ] || refuse "the workspace is not archived"
    mv "$ARCH" "$LIVE" || fail move
    start "$LIVE" || fail start
    say '"done":true,"state":"live"' ;;
  transfer)
    OTHER="$4"; [ -n "$OTHER" ] || refuse "no other base named"
    [ -d "$LIVE" ] || refuse "the workspace has no live root"
    [ -e "$OTHER/live/$NAME" ] && refuse "the other base holds the workspace"
    mkdir -p "$OTHER/live" "$OTHER/archived" "$OTHER/index"
    stop "$LIVE" || fail stop
    (cd "$BASE/live" && tar -cf - --exclude='./eidnara/lifecycle/generations/*' -C "$LIVE" .) | (mkdir -m 700 "$OTHER/live/$NAME" && tar -xpf - -C "$OTHER/live/$NAME") || fail copy
    printf '%s\n' "$WS" > "$OTHER/index/$NAME"
    a=$(files "$LIVE" | sha256sum | cut -c1-64); b=$(files "$OTHER/live/$NAME" | sha256sum | cut -c1-64)
    start "$LIVE" || fail "start of the source"
    [ "$a" = "$b" ] || fail "the copy differs from the source"
    say "\"done\":true,\"bytes\":$(bytes "$OTHER/live/$NAME"),\"files\":$(files "$OTHER/live/$NAME" | wc -l),\"digest\":\"$a\"" ;;
  delete)
    [ -d "$LIVE" ] || [ -d "$ARCH" ] || refuse "the workspace has no root"
    if [ -d "$LIVE" ]; then stop "$LIVE" || fail stop; fi
    rm -rf "$LIVE" "$ARCH" "$BASE/index/$NAME" || fail remove
    say '"done":true,"state":"gone"' ;;
  digest)
    r="$LIVE"; [ -d "$r" ] || r="$ARCH"; [ -d "$r" ] || refuse "the workspace has no root"
    say "\"done\":true,\"files\":$(files "$r" | wc -l),\"bytes\":$(bytes "$r"),\"digest\":\"$(files "$r" | sha256sum | cut -c1-64)\"" ;;
  list)
    for f in "$BASE"/index/*; do
      [ -f "$f" ] || continue
      n=$(basename "$f"); st=gone; r=""
      [ -d "$BASE/live/$n" ] && { st=live; r="$BASE/live/$n"; }
      [ -d "$BASE/archived/$n" ] && { st=archived; r="$BASE/archived/$n"; }
      printf '{"workspace":"%s","root":"%s","state":"%s","bytes":%s}\n' "$(cat "$f")" "$n" "$st" "$([ -n "$r" ] && bytes "$r" || echo 0)"
    done ;;
  *) echo "ws.sh: unknown act $ACT" >&2; exit 1 ;;
esac
