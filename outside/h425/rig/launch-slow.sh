#!/bin/sh
# Seat h425: a launch that takes 6 seconds to come up (as a store that is still starting would hold it), then the wrapper.
sleep 6
exec /data/tsw/tmp/h425.NqDb/rig/launch-cwd.sh
