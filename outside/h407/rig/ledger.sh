#!/bin/bash
# ledger.sh <label>: what the Kernel store of the data root holds of the operator's orders, read with sqlite3 from a copy
# of its three files (seat h407): the rows of commit_log by digest, producer and cause; the daemon's archive commits
# with their actor; the operator_remediation change events with the operator's name in their payload.
S=/data/tsw/tmp/h407.idhBxC
label=$1; R=${ROOT:-a}
rm -rf $S/t/kc; mkdir -p $S/t/kc; cp $S/$R/eidnara/context/kernel/kernel.sqlite* $S/t/kc/
db=$S/t/kc/kernel.sqlite
echo "## $label ($(date -u +%H:%M:%SZ))"
echo "-- commit_log by the first 16 digits of the key, producer and cause"
sqlite3 -header $db "select substr(operation_key,1,16) as digest16, producer, cause, count(*) as n, min(commit_seq) as first_seq, max(commit_seq) as last_seq, datetime(max(recorded_at)/1000,'unixepoch') as last_at from commit_log group by 1,2,3 order by first_seq;"
echo "-- the daemon's archive commits"
sqlite3 -header $db "select commit_seq, substr(operation_key,1,16) as digest16, substr(operation_key,66,22) as state, datetime(recorded_at/1000,'unixepoch') as at_utc, actor from commit_log where producer='eidnara-daemon/kernel-archive' order by commit_seq;"
echo "-- the operator_remediation change events"
sqlite3 -header $db "select e.commit_seq as seq, datetime(c.recorded_at/1000,'unixepoch') as at_utc, c.producer, c.cause, count(*) as events, json_extract(cast(e.payload as text),'\$.audit.operator_id') as operator_id from change_event e join commit_log c using(commit_seq) where e.change_kind='operator_remediation' group by 1 order by 1;"
rm -rf $S/t/kc
