#!/bin/sh
# Seat h425, a prototype of one sentence: a launch that cannot bind answers the client's `initialize` with an error
# that names the refusal's word, and then ends with status 3, where today it ends before any line. No daemon is asked.
read -r line
id=$(printf '%s' "$line" | sed -n 's/.*"id":\([0-9]*\).*/\1/p')
printf '{"jsonrpc":"2.0","id":%s,"error":{"code":-32002,"message":"eidnara: the launch could not bind (daemon_unreachable): no daemon runs under the data root; run `eidnara daemon start` and start the harness again"}}\n' "${id:-0}"
echo '{"event":"answered","request_id":"launch","refusal":"daemon_unreachable"}' >&2
exit 3
