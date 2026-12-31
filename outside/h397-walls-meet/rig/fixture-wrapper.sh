#!/bin/bash
# Stands in the place of the fixture daemon for one e2e run of the outside seat h397: starts the fixture under a
# trace of the file and socket calls of itself and of every child, the daemon's own model children among them.
exec strace -f -qq -y -e trace=%file,connect,bind,listen -o "/data/tsw/tmp/h397.pwuEH0/strace-fx/fx.$$.txt" /data/tsw/checkout/target/debug/examples/direct_host_fixture "$@"
