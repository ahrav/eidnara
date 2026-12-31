#!/bin/sh
# Seat h425: the wrapper `launch-cwd.sh` with each line that the client sends kept in a file, method by method,
# so that the seat can read whether a client went on behind the server's answer to `initialize`.
S=/data/tsw/tmp/h425.NqDb
in=${H425_LAUNCH_LOG:-$S/out/launch-cwd.log}.in
tee -a "$in" | "$S/rig/launch-cwd.sh"
