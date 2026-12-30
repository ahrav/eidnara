#!/bin/sh
# run.sh <case> <fill> <steps> [NAME=value ...]: one case of the h328 rig on a fresh data root, or with H328_REOPEN=1
# on the root that an earlier run of the case left. H328_HOME names the scratch directory that holds the cases (c/),
# and H328_BIN the built test binary (target/release/deps/workspace_lifecycle-*).
set -u
case_name=$1; fill=$2; steps=$3; shift 3
home=${H328_HOME:?the scratch directory}
bin=${H328_BIN:?the test binary}
case_dir=$home/c/$case_name
mkdir -p "$case_dir"
for pair in "$@"; do export "$pair"; done
out=${H328_OUT:-run}
XDG_CONFIG_HOME=$home/xdg-config XDG_DATA_HOME=$home/xdg-data \
H328_CASE=$case_dir H328_FILL=$fill H328_STEPS=$steps H328_OUT=$out \
  "$bin" --ignored --exact outside_h328_rebuild::h328_run --nocapture > "$case_dir/$out.stdout" 2> "$case_dir/$out.stderr"
echo "exit $? $case_name $out"
