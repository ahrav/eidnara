# The operator's shell of seat h417: one login (a scratch HOME), the installed product on PATH, nothing else of
# the seat's own environment (no AWS_PROFILE, no PI_* of the seat's own session).
S=/data/tsw/tmp/h417.vJHEAt
I=$S/install
EH=$I/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host
A=$S/a
B=$S/b
# op <NAME=value>... <command>: one launch line of the operator, with exactly the variables written into it.
op() { env -i HOME="$S/home" PATH="/opt/node/line-24/bin:$I/node_modules/.bin:/usr/local/bin:/usr/bin:/bin" TMPDIR="$TMPDIR" TERM=dumb LANG=C.UTF-8 "$@"; }
