#!/bin/bash
# Outside seat h459: a gateway whose daemon is stopped behind the answer to its first line, the Bind.
coproc GW { /data/tsw/tmp/h459.IC7pb3/tip/build/payload/bin/eidnara-host gateway; }
IFS= read -r line; printf '%s\n' "$line" >&"${GW[1]}"; IFS= read -r said <&"${GW[0]}"; printf '%s\n' "$said"
XDG_CONFIG_HOME=/data/tsw/tmp/h459.IC7pb3/cfg XDG_DATA_HOME=/data/tsw/tmp/h459.IC7pb3/tip/data /data/tsw/tmp/h459.IC7pb3/tip/build/payload/bin/eidnara-host stop > /dev/null 2>&1
while IFS= read -r line; do printf '%s\n' "$line" >&"${GW[1]}" || break; IFS= read -r said <&"${GW[0]}" || break; printf '%s\n' "$said"; done
