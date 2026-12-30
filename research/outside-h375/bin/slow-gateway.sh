#!/bin/bash
# slow-gateway: waits, then is the gateway.
sleep 4
exec /data/tsw/checkout/packages/host-linux-x64-gnu/payload/bin/eidnara-host "$@"
