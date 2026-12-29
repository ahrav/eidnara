#!/bin/bash
# The person's run of the host task for a hand cell: hostrun.sh <cell> <install> <folder> [secs before the kill]
S=/data/tsw/tmp/h288.RugW
cell=$1; install=$2; dir=$3; secs=${4:-0}
cmd="$S/src/target/debug/examples/host_task $S/w/$cell/task.state $dir deploy $S/$install/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host gateway"
if [ "$secs" != 0 ]; then
  env -i HOME=$S/hl-$cell PATH=/usr/bin:/bin XDG_DATA_HOME=$S/d/$cell ${HOST_TASK_PRINCIPAL:+HOST_TASK_PRINCIPAL=$HOST_TASK_PRINCIPAL} ${HOST_TASK_VERSIONS:+HOST_TASK_VERSIONS=$HOST_TASK_VERSIONS} ${HOST_TASK_LABELS:+HOST_TASK_LABELS=$HOST_TASK_LABELS} $cmd 2>&1 &
  pid=$!; sleep "$secs"; kill -9 $pid; wait $pid 2>/dev/null; echo "(killed with SIGKILL after $secs s)"
else
  env -i HOME=$S/hl-$cell PATH=/usr/bin:/bin XDG_DATA_HOME=$S/d/$cell ${HOST_TASK_PRINCIPAL:+HOST_TASK_PRINCIPAL=$HOST_TASK_PRINCIPAL} ${HOST_TASK_VERSIONS:+HOST_TASK_VERSIONS=$HOST_TASK_VERSIONS} ${HOST_TASK_LABELS:+HOST_TASK_LABELS=$HOST_TASK_LABELS} $cmd 2>&1; echo "(exit $?)"
fi
