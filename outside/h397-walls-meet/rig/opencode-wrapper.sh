#!/bin/bash
# Stands first on the PATH of the e2e run of the outside seat h397: starts OpenCode 1.19.6, and under
# H397_STRACE_DIR traces the file and socket calls of that process and its children into one file a start.
real=/home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe
if [ -n "$H397_STRACE_DIR" ] && [ "$1" != "--version" ]; then
  exec strace -f -qq -y -e trace=%file,connect,bind,listen,flock -o "$H397_STRACE_DIR/oc.$$.txt" "$real" "$@"
fi
exec "$real" "$@"
