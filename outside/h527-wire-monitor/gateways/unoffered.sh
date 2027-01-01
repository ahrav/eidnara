#!/bin/sh
# The scripted gateway that binds at version 7, for a host that hands its gateway an environment of its own.
UNOFFERED_VERSION=7 exec "$(dirname "$0")/always-changed.sh"
