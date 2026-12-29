#!/bin/bash
# The person's run of the host task: host.sh <cell> <install> <directory> [query]. Data root d/<cell>, state w/<cell>/task.state.
S=/data/tsw/tmp/h288.RugW
cell=$1; install=$2; dir=$3; query=${4:-deploy}
exec env -i HOME=$S/hl-none PATH=/usr/bin:/bin XDG_DATA_HOME=$S/d/$cell $S/src/target/debug/examples/host_task $S/w/$cell/task.state "$dir" "$query" $S/$install/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host gateway
