#!/bin/sh
# The scripted gateway that gives a `write` no answer, for a host that hands its gateway an environment of its own.
SILENT=1 exec "$(dirname "$0")/write-unavailable.sh"
