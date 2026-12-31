#!/bin/bash
# Outside seat h459: a gateway that keeps each line it is sent in the file named by SENT.
tee "$SENT" | /data/tsw/tmp/h459.IC7pb3/tip/build/payload/bin/eidnara-host gateway "$@"
