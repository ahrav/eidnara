#!/bin/bash
# A processor load of the seat's own making: <count> shells that spin, each started here and ended here by its own id.
# Seat h334 (explore, system).
#
#   load.sh start <pid file> <count>
#   load.sh stop <pid file>
set -u
case "$1" in
start)
    : > "$2"
    for ((i = 0; i < $3; i++)); do
        bash -c 'while :; do :; done' &
        echo $! >> "$2"
    done
    ;;
stop)
    while read -r pid; do kill "$pid" 2>/dev/null; done < "$2"
    ;;
esac
