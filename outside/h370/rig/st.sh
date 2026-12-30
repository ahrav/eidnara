#!/bin/bash
# st.sh '<json>': one operation of the stage (seat h370, after seat h342).
curl -s -m 320 -X POST --data-binary "$1" http://127.0.0.1:18500/
