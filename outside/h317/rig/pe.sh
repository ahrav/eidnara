#!/bin/bash
# Seat h317: one person's shell. pe.sh <who> <command...>. ada works on the team's data root; ben and cyd each have a
# home and a data root of their own, and a scripted model of their own behind a proxy. Nothing of the login is read.
S=/data/tsw/tmp/h317.Qb7FF2
who=$1; shift
case "$who" in
  ada) root=$S/d/team; port=18316;;
  ben) root=$S/d/ben; port=18317;;
  cyd) root=$S/d/cyd; port=18318;;
  dan) root=$S/d/dan; port=18318;;
  eve) root=$S/d/eve; port=18318;;
  fay) root=$S/d/fay; port=18317;;
  gus) root=$S/d/gus; port=18318;;
  hal) root=$S/d/hal; port=18317;;
  ivy) root=$S/d/ivy; port=18318;;
  base) root=$S/d/base; port=18317;;
  *) echo "who?" >&2; exit 2;;
esac
peer=$who; [ "$who" = hal ] && peer=ben; [ "$who" = ivy ] && peer=cyd; [ "$who" = fay ] && peer=ben; [ "$who" = gus ] && peer=cyd; [ "$who" = dan ] && peer=cyd; [ "$who" = eve ] && peer=cyd; [ "$who" = base ] && peer=ben; [ "$who" = ada ] && peer=ben
mkdir -p "$S/h/$who" "$root" "$S/t/$who"; chmod 700 "$root"
exec env -i HOME=$S/h/$who PATH=/opt/node/line-24/bin:$S/inst/node_modules/.bin:$S/bin:/usr/local/bin:/usr/bin:/bin TERM=xterm-256color LANG=C.UTF-8 TMPDIR=$S/t/$who XDG_DATA_HOME=$root AWS_ACCESS_KEY_ID=AKIDH317SCRIPTEDONLY AWS_SECRET_ACCESS_KEY=h317/scripted+only/secret AWS_REGION=us-east-1 HTTPS_PROXY=http://127.0.0.1:$port NODE_EXTRA_CA_CERTS=$S/peer-$peer/cert.pem "$@"
