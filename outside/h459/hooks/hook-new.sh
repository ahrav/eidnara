#!/bin/bash
# writes a new memory into ws-new while the example reads its results again
XDG_CONFIG_HOME=/data/tsw/tmp/h459.IC7pb3/cfg XDG_DATA_HOME=/data/tsw/tmp/h459.IC7pb3/tip/data /data/tsw/tmp/h459.IC7pb3/tip/build/payload/bin/eidnara-host gateway --seed '{"workspace":"ws-new","existing_project":false,"write":{"put":{"name":"broken","memory":{"category":"FACT","summary":"the harbor crane is out of order since this morning","rationale":"","source_kind":"user","lineage":"eidnara_memory"}}}}'
