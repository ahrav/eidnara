#!/bin/bash
# Seat h302, joint L: the lifecycle commands of build A at a data root on which the daemon of build B runs.
# Usage: l-pair.sh A B     prints one JSON line
S=/data/tsw/tmp/h302.eBtHty
A=$1; B=$2
D="$S/d/l-$A-$B"; rm -rf "$D"; mkdir -m 700 "$D"; mkdir -p "$S/out/L"
host() { local v=$1; shift; env -i XDG_DATA_HOME="$D" EIDNARA_HOST_TEST_PHASE_CAP_MS=30000 EIDNARA_HOST_TEST_ALLOW_SELF_EXEC=1 "$S/bin/$v/eidnara-host" "$@" < /dev/null 2>&1 | head -1; }
brief() { jq -c '[.ok, .state, .reason, .remediation]' 2>/dev/null || echo '"unreadable"'; }
b_start=$(host "$B" start --payload-dir "$S/payload" | brief)
a_status=$(host "$A" status | brief)
a_start=$(host "$A" start --payload-dir "$S/payload" | brief)
b_status_1=$(host "$B" status | brief)
a_restart=$(host "$A" restart --payload-dir "$S/payload" | brief)
a_status_2=$(host "$A" status | brief)
b_status_2=$(host "$B" status | brief)
b_stop=$(host "$B" stop | brief)
a_status_3=$(host "$A" status | brief)
a_stop=$(host "$A" stop | brief)
b_status_3=$(host "$B" status | brief)
left=$(ps -eo args | grep -c "^$S/bin/.*eidnara-host serve" )
printf '{"pair":"%s-%s","b_start":%s,"a_status":%s,"a_start":%s,"b_status_1":%s,"a_restart":%s,"a_status_2":%s,"b_status_2":%s,"b_stop":%s,"a_status_3":%s,"a_stop":%s,"b_status_3":%s}\n' "$A" "$B" "$b_start" "$a_status" "$a_start" "$b_status_1" "$a_restart" "$a_status_2" "$b_status_2" "$b_stop" "$a_status_3" "$a_stop" "$b_status_3" > "$S/out/L/$A-$B.json"
rm -rf "$D"
echo "L $A $B done"
