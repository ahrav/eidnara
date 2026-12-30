#!/bin/bash
# h343 state dump of one scratch data root: Kernel rows that hold or name a text, the artifact objects, and
# how many times each marker word stands in each file under the root.
# usage: dump.sh <root> <marker> [<marker> ...]
S=${H343_SCRATCH:-/data/tsw/tmp/h343.BxVxQW}
root="$1"; shift
D="$S/$root/data"; K="$D/eidnara/context/kernel"
q() { sqlite3 -readonly -separator ' | ' "$K/kernel.sqlite" "$1" 2>&1; }
echo "## decisions (object, kind, live, text of the payload cut at 90 bytes)"
q "select substr(d.object_id,1,20), d.decision_kind, case when d.invalidated_commit_seq is null then 'live' else 'retired@'||d.invalidated_commit_seq end, 'c'||d.created_commit_seq, substr(replace(cast(d.decision_payload as text),char(10),' '),1,150) from decisions d order by d.created_commit_seq, d.object_id;"
echo "## evidence (evidence, digest, bytes, class, live)"
q "select substr(evidence_id,1,18), substr(artifact_digest,1,10)||'..'||substr(artifact_digest,55,10), byte_length, retention_class, coalesce(retain_until,'-'), case when invalidated_commit_seq is null then 'live' else 'retired@'||invalidated_commit_seq end, 'c'||created_commit_seq from evidence_meta order by created_commit_seq, evidence_id;"
echo "## observations (kind, evidence, live)"
q "select observation_kind, substr(coalesce(evidence_id,'-'),1,18), case when invalidated_commit_seq is null then 'live' else 'retired@'||invalidated_commit_seq end, 'c'||created_commit_seq from observations order by created_commit_seq, object_id;"
echo "## consumers, tombstones, barriers, pins"
q "select 'consumer', consumer_id, checkpoint_commit_seq from outbox_consumers;"
q "select 'tombstone', substr(artifact_digest,1,10), commit_seq from artifact_purge_tombstones;"
q "select 'barrier', substr(artifact_digest,1,10), delete_commit_seq, coalesce(completed_at,'open') from deletion_backfill_barriers;"
q "select 'tip', max(commit_seq) from commit_log;"
echo "## artifact objects"
( cd "$K/artifacts/objects" 2>/dev/null && find . -type f | sort | while read -r f; do printf '%s %s bytes: %s\n' "$f" "$(stat -c %s "$f")" "$(head -c 60 "$f" | tr '\n' ' ')"; done )
echo "## marker counts by file (grep -a -o | wc -l)"
for m in "$@"; do
  find "$D" -type f ! -name '*.sock' 2>/dev/null | sort | while read -r f; do
    n=$(grep -a -o -- "$m" "$f" 2>/dev/null | wc -l)
    [ "$n" -gt 0 ] && printf '%s: %s in %s\n' "$m" "$n" "${f#$D/}"
  done
done
exit 0
