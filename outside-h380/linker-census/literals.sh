#!/bin/sh
# Outside seat h380: a second instrument beside the symbol table. A string that only unreachable code names is
# dropped with it, also from an optimized binary, where inlining leaves the symbol table silent.
# Usage: literals.sh <binary>...
set -eu
check() {
    kind=$1
    literal=$2
    line="$kind | $literal"
    for bin in $BINS; do
        count=$(strings -a "$bin" | grep -c -F -- "$literal" || true)
        line="$line | $count"
    done
    echo "$line"
}
BINS="$*"
echo "expected | literal | $(echo "$BINS" | sed 's/ / | /g')"
# What the unshipped parts alone name.
check absent "INSERT INTO artifact_purge_tombstones"
check absent "INSERT INTO deletion_backfill_barriers"
check absent "deletion_barrier_abandon"
check absent "INSERT INTO outbox_publication"
check absent "applicability.stale"
check absent "applicability.historical"
check absent "eidnara-daemon/git-reconcile"
check absent "git inventory reconciliation"
check absent "kernel-backup-"
check absent "pin_kind='backup'"
# What the shipped ends name.
check present "INSERT INTO anchors"
check present "source-session-retire"
check present "source-document-retire"
check present "repository document left the list"
check present "tool re-run retirement"
check present "source-citation-end"
check present "INSERT INTO alignment_projection_state"
check present "eidnara-kernel-restore-marker-v1"
