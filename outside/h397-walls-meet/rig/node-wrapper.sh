#!/bin/bash
# Stands first on the PATH of the e2e run of the outside seat h397: starts the Node of line 24, and under
# H397_STRACE_DIR traces the file and socket calls of that process and its children into one file a start.
real=/opt/node/line-24/bin/node
if [ -n "$H397_STRACE_DIR" ] && [ "$1" != "--version" ]; then
  exec strace -f -qq -y -e trace=%file,connect,bind,flock,fcntl -o "$H397_STRACE_DIR/pi.$$.txt" "$real" "$@"
fi
exec "$real" "$@"
