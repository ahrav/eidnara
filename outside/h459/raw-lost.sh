#!/bin/bash
# Outside seat h459: one gateway; a Bind, then the daemon is stopped, then two Finds: both sources, and host_records alone.
export XDG_CONFIG_HOME=/data/tsw/tmp/h459.IC7pb3/cfg XDG_DATA_HOME=/data/tsw/tmp/h459.IC7pb3/tip/data
coproc GW { /data/tsw/tmp/h459.IC7pb3/tip/build/payload/bin/eidnara-host gateway 2> /data/tsw/tmp/h459.IC7pb3/raw-lost.err; }
ask() { printf '%s\n' "$1" >&"${GW[1]}"; IFS= read -r said <&"${GW[0]}"; printf '%s\n' "$said"; }
bound=$(ask '{"bind":{"request_id":"b1","versions":[2],"workspace":"ws-stop","principal":"ada","host_session":"raw","sources":["memory","host_records"],"operations":["find","read"]}}')
handle=$(printf '%s' "$bound" | jq -r .handle)
printf '%s\n' "$bound" | jq -c 'del(.handle)'
/data/tsw/tmp/h459.IC7pb3/tip/build/payload/bin/eidnara-host stop > /dev/null 2>&1
C='[{"source":"host_records","key":"crane-rota","revision":5,"fields":["the harbor crane is serviced on friday"]},{"source":"host_records","key":"tide-table","revision":3,"fields":["the harbor tide turns at nine"]}]'
ask "{\"find\":{\"request_id\":\"f1\",\"handle\":\"$handle\",\"query\":\"harbor crane\",\"sources\":[\"memory\",\"host_records\"],\"limit\":32,\"deadline_ms\":5000,\"candidates\":$C}}"
ask "{\"find\":{\"request_id\":\"f2\",\"handle\":\"$handle\",\"query\":\"harbor crane\",\"sources\":[\"host_records\"],\"limit\":32,\"deadline_ms\":5000,\"candidates\":$C}}"
exec {GW[1]}>&-
wait
