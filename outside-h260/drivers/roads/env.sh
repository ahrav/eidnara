# env.sh: the environment of every command of helper R (seat h260). Source it first.
# Bun 1.3.14 and Node of line 24 come first on the PATH; HOME, the XDG homes and TMPDIR are in the scratch directory.
export PATH=/opt/node/line-24/bin:$PATH
export R=/data/tsw/tmp/h260.FVfAD5/r
export REAL_HOME=/home/tsw
export CARGO_HOME=${CARGO_HOME:-$REAL_HOME/.cargo}
export RUSTUP_HOME=${RUSTUP_HOME:-$REAL_HOME/.rustup}
export HOME=$R/home
export XDG_CONFIG_HOME=$R/home/config
export XDG_DATA_HOME=$R/home/data
export XDG_CACHE_HOME=$R/home/cache
export TMPDIR=$R/tmp
mkdir -p "$HOME" "$XDG_CONFIG_HOME" "$XDG_DATA_HOME" "$XDG_CACHE_HOME" "$TMPDIR" "$R/out" "$R/logs"
