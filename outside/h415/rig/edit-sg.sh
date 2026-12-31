#!/bin/bash
# h415 rig: the one edit of case sg: the person writes the list and source capture into the file at once.
S=/data/tsw/tmp/h415.82gIwn
$S/rig/userfile2.sh $1 '"retention": { "transient_tools": ["bash"] }, "source_capture": { "enabled": true },' ''
echo "file written at $(date -u +%H:%M:%S) UTC:"; cat $S/$1/c/eidnara/eidnara.jsonc
