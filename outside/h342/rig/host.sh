#!/bin/bash
# host.sh <root name> <args...>: the operator's eidnara-host with the HOME and XDG_DATA_HOME of the daemon (seat h342).
S=/data/tsw/tmp/h342.zRFFH2
root=$1; shift
exec env -i HOME=${H342_HOME:-$S/h-op} XDG_DATA_HOME=$S/d/$root PATH=/opt/node/line-24/bin:$S/i/node_modules/.bin:$S/g/bin:/usr/local/bin:/usr/bin:/bin TMPDIR=$S/t/op LANG=C.UTF-8 $S/i/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host "$@"
