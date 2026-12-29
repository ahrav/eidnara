# Seat h203's environment for the driver process: a HOME, cache and temporary directory of its own.
S=/data/tsw/tmp/h260.FVfAD5/w
export PATH=/opt/node/line-24/bin:/home/tsw/.local/bin:/home/tsw/.cargo/bin:/usr/local/bin:/usr/bin:/bin
export HOME=$S/h XDG_CACHE_HOME=$S/cache TMPDIR=$S/t
export USER=tsw LOGNAME=tsw LANG=C.UTF-8 SHELL=/bin/bash TERM=dumb
unset XDG_DATA_HOME XDG_CONFIG_HOME XDG_STATE_HOME PI_CODING_AGENT_DIR
