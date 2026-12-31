#!/bin/bash
# pj.sh <root>: `eidnara projects --json` of the installed command line under one data root, as one compact line of
# digest16=memories[/waiting] pairs, with `more` (seat h439). The whole answers stand in the looks of t.sh.
S=$(cat ~/research/outside/scratch-path.txt)
root=${1:-a}
cd $S/i && env -i HOME=$S/home XDG_CONFIG_HOME=$S/cfg-$root XDG_DATA_HOME=$S/$root PATH=$S/i/node_modules/.bin:/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin TMPDIR=$S/t LANG=C.UTF-8 eidnara projects --json | jq -r '[.projects[] | "\(.digest[0:8])=\(.memories)" + (if .path then " path=\(.path) dir=\(.directory)" else "" end) + (if (.waiting|length)>0 then " waiting=\(.waiting|tostring)" else "" end)] | join("  ")' 2>&1
