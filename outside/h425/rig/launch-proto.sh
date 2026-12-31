#!/bin/sh
# Seat h425: launch-cwd.sh with the gateway of the seat's prototype build (the branch's two prototype commits) in the
# place of the installed one; the daemon is the installed build. Below, launch-cwd.sh as it stands:
# Seat h425, a prototype for a harness whose registration is one for the whole home: the launch names the directory
# that the harness starts the server in as the project's directory, written out as JSON text. It keeps the launch's
# own lines on standard error in a file, with the directory, so that the seat can read which revision a client offered.
S=/data/tsw/tmp/h425.NqDb
EH=$S/proto/eidnara-host
d=$(pwd -P)
esc=$(printf '%s' "$d" | sed 's/\\/\\\\/g; s/"/\\"/g')
log=${H425_LAUNCH_LOG:-$S/out/launch-cwd.log}
echo "{\"wrapper\":\"start\",\"cwd\":\"$esc\",\"at\":\"$(date -u +%H:%M:%S)\"}" >> "$log"
XDG_DATA_HOME=${H425_DATA_ROOT:-$S/d/p1} exec "$EH" gateway --tools "{\"request_id\":\"launch\",\"versions\":[1],\"workspace\":\"ws-cwd\",\"principal\":\"me\",\"host_session\":\"tools-1\",\"sources\":[\"memory\"],\"operations\":[\"find\",\"read\"],\"directory\":\"$esc\",\"existing_project\":true}" 2>> "$log"
